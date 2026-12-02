//! Decoding sources fed into rodio.
//!
//! MP3/AAC/Vorbis/FLAC/WAV are decoded by `rodio::Decoder` (symphonia 0.5 inside).
//! OPUS is decoded here: the Ogg container is read with `ogg`, the codec with
//! `opus` (libopus), because neither rodio nor symphonia decodes Opus.

use std::fs::File;
use std::path::Path;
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
    reader: PacketReader<File>,
    decoder: Decoder,
    pcm: Vec<f32>,
    frame_samples: usize,
    cursor: usize,
    done: bool,
    channels: ChannelCount,
    sample_rate: SampleRate,
}

impl OpusSource {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|error| error.to_string())?;
        let reader = PacketReader::new(file);
        let decoder =
            Decoder::new(OPUS_RATE, Channels::Stereo).map_err(|error| error.to_string())?;

        // Preallocated once: the decode loop must not allocate per packet.
        let pcm = vec![0.0; MAX_FRAME * OPUS_CHANNELS as usize];

        Ok(Self {
            reader,
            decoder,
            pcm,
            frame_samples: 0,
            cursor: 0,
            done: false,
            channels: ChannelCount::new(OPUS_CHANNELS).expect("stereo is not zero"),
            sample_rate: SampleRate::new(OPUS_RATE).expect("48 kHz is not zero"),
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

            // shortcut: Opus pre-skip and the last-packet granule are ignored,
            // so a file may start or end with a few milliseconds of padding.
            // Upgrade when gapless playback is requested.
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
        None
    }

    fn try_seek(&mut self, _position: Duration) -> Result<(), SeekError> {
        Err(SeekError::NotSupported {
            underlying_source: "opus",
        })
    }
}
