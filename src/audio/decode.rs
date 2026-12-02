//! Decoding sources fed into rodio.
//!
//! MP3/AAC/Vorbis/FLAC/WAV are decoded by `rodio::Decoder` (symphonia 0.5 inside).
//! OPUS is decoded here: the Ogg container is read with `ogg`, the codec with
//! `opus` (libopus), because neither rodio nor symphonia decodes Opus.

use std::fs::File;
use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ogg::PacketReader;
use opus::{Channels, Decoder};
use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};

const OPUS_RATE: u32 = 48_000;
const OPUS_CHANNELS: u16 = 2;
/// 120 ms at 48 kHz is the largest Opus frame.
const MAX_FRAME: usize = 5_760;

pub struct OpusSource {
    path: PathBuf,
    reader: PacketReader<File>,
    decoder: Decoder,
    pcm: Vec<f32>,
    frame_samples: usize,
    cursor: usize,
    done: bool,
    channels: ChannelCount,
    sample_rate: SampleRate,
    total: Option<Duration>,
    serial: Option<u32>,
}

impl OpusSource {
    pub fn open(path: &Path) -> Result<Self, String> {
        let path = path.to_path_buf();
        let mut reader = open_reader(&path)?;
        let (total, serial) = scan_stream(&mut reader)?;
        skip_headers(&mut reader)?;

        Ok(Self {
            path,
            reader,
            decoder: new_decoder()?,
            // Preallocated once: the decode loop must not allocate per packet.
            pcm: vec![0.0; MAX_FRAME * OPUS_CHANNELS as usize],
            frame_samples: 0,
            cursor: 0,
            done: false,
            channels: ChannelCount::new(OPUS_CHANNELS).expect("stereo is not zero"),
            sample_rate: SampleRate::new(OPUS_RATE).expect("48 kHz is not zero"),
            total,
            serial,
        })
    }

    fn decode_next_packet(&mut self) -> bool {
        loop {
            let packet = match self.reader.read_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => {
                    self.done = true;
                    return false;
                }
                Err(error) => {
                    log::warn!("opus: container error, stopping: {error}");
                    self.done = true;
                    return false;
                }
            };

            if packet.data.is_empty() {
                continue;
            }

            // shortcut: Opus pre-skip is ignored, so a file may start with a
            // few milliseconds of silence. Upgrade when gapless is requested.
            match self
                .decoder
                .decode_float(&packet.data, &mut self.pcm, false)
            {
                Ok(samples_per_channel) => {
                    self.frame_samples = samples_per_channel;
                    self.cursor = 0;

                    if samples_per_channel > 0 {
                        return true;
                    }
                }
                Err(error) => {
                    log::warn!("opus: packet decode error, skipping: {error}");
                    continue;
                }
            }
        }
    }

    fn restart(&mut self) -> Result<(), String> {
        self.reader = open_reader(&self.path)?;
        skip_headers(&mut self.reader)?;
        self.decoder = new_decoder()?;
        self.cursor = 0;
        self.frame_samples = 0;
        self.done = false;

        Ok(())
    }
}

impl Iterator for OpusSource {
    type Item = Sample;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let interleaved = self.frame_samples * OPUS_CHANNELS as usize;

            if self.cursor < interleaved {
                let sample = self.pcm[self.cursor];
                self.cursor += 1;
                return Some(sample as Sample);
            }

            if self.done || !self.decode_next_packet() {
                return None;
            }
        }
    }
}

impl Source for OpusSource {
    fn current_span_len(&self) -> Option<usize> {
        // Constant format: rodio's resampler must not wrap the source.
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        let Some(serial) = self.serial else {
            return Err(not_supported());
        };

        let goal = (position.as_secs_f64() * OPUS_RATE as f64) as u64;

        match self.reader.seek_absgp(Some(serial), goal) {
            Ok(true) => {
                // libopus keeps predictive state; a seek must start a new decoder.
                self.decoder = new_decoder().map_err(|_| not_supported())?;
                self.cursor = 0;
                self.frame_samples = 0;
                self.done = false;

                Ok(())
            }
            _ => {
                // The reader position is unknown after a failed seek.
                let _ = self.restart();
                Err(not_supported())
            }
        }
    }
}

fn not_supported() -> SeekError {
    SeekError::NotSupported {
        underlying_source: "opus",
    }
}

fn open_reader(path: &Path) -> Result<PacketReader<File>, String> {
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;

    Ok(PacketReader::new(file))
}

fn new_decoder() -> Result<Decoder, String> {
    Decoder::new(OPUS_RATE, Channels::Stereo).map_err(|error| error.to_string())
}

/// Walks every packet header to find the last granule position (total sample
/// count) and the logical stream serial, then rewinds to the start.
///
/// shortcut: this walks the whole container once per Opus track; the library
/// will supply the duration from tags later, and this scan becomes a fallback.
fn scan_stream(reader: &mut PacketReader<File>) -> Result<(Option<Duration>, Option<u32>), String> {
    let mut serial = None;
    let mut last = 0u64;

    loop {
        match reader.read_packet() {
            Ok(Some(packet)) => {
                if serial.is_none() {
                    serial = Some(packet.stream_serial());
                }

                let granule = packet.absgp_page();

                if granule != u64::MAX {
                    last = granule;
                }
            }
            Ok(None) => break,
            Err(error) => return Err(error.to_string()),
        }
    }

    reader
        .seek_bytes(SeekFrom::Start(0))
        .map_err(|error| error.to_string())?;

    let total = (last > 0).then(|| Duration::from_secs_f64(last as f64 / OPUS_RATE as f64));

    Ok((total, serial))
}

/// Consumes the `OpusHead` and `OpusTags` packets so the decoder never sees them.
fn skip_headers(reader: &mut PacketReader<File>) -> Result<(), String> {
    let head = reader
        .read_packet()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| String::from("empty Ogg stream"))?;

    if !head.data.starts_with(b"OpusHead") {
        return Err(String::from("Ogg stream is not Opus"));
    }

    match reader.read_packet() {
        Ok(Some(tags)) if tags.data.starts_with(b"OpusTags") => Ok(()),
        Ok(Some(_)) => Err(String::from("Opus stream has no tags packet")),
        Ok(None) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
