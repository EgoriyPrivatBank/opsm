//! Opens a file and returns a decodable source for any supported format.

use std::fs::File;
use std::path::Path;

use rodio::source::Source;

use crate::audio::decode::OpusSource;

/// Extensions the player accepts. Opus-in-Ogg also appears as `.ogg`,
/// so a failed regular decode falls back to the Opus path.
pub const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "m4a", "aac", "ogg", "opus", "flac", "wav"];

pub fn open(path: &Path) -> Result<Box<dyn Source + Send>, String> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if extension != "opus" {
        match open_symphonia(path) {
            Ok(source) => return Ok(source),
            Err(symphonia_error) => {
                if extension != "ogg" {
                    return Err(symphonia_error);
                }

                // Ogg may carry Opus instead of Vorbis; retry through libopus.
                return open_opus(path)
                    .map_err(|opus_error| format!("{symphonia_error}; {opus_error}"));
            }
        }
    }

    open_opus(path)
}

fn open_symphonia(path: &Path) -> Result<Box<dyn Source + Send>, String> {
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;

    let decoder =
        rodio::Decoder::try_from(file).map_err(|error| format!("{}: {error}", path.display()))?;

    Ok(Box::new(decoder))
}

fn open_opus(path: &Path) -> Result<Box<dyn Source + Send>, String> {
    OpusSource::open(path).map(|source| Box::new(source) as Box<dyn Source + Send>)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// 16-bit PCM mono WAV with a 440 Hz sine, 0.5 s at 8 kHz.
    fn write_wav() -> std::path::PathBuf {
        let rate = 8_000u32;
        let samples = rate / 2;
        let data_size = samples * 2;
        let mut bytes = Vec::new();

        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
        bytes.extend_from_slice(&rate.to_le_bytes());
        bytes.extend_from_slice(&(rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_size.to_le_bytes());

        for index in 0..samples {
            let value = (440.0 * index as f32 / rate as f32 * std::f32::consts::TAU).sin();
            bytes.extend_from_slice(&((value * 8_000.0) as i16).to_le_bytes());
        }

        let path = std::env::temp_dir().join(format!("opsm-test-{}.wav", std::process::id()));
        let mut file = File::create(&path).expect("create test wav");
        file.write_all(&bytes).expect("write test wav");

        path
    }

    #[test]
    fn opens_generated_wav_with_duration() {
        let path = write_wav();
        let source = open(&path).expect("wav opens");

        assert_eq!(source.channels().get(), 1);
        assert_eq!(source.sample_rate().get(), 8_000);

        let duration = source.total_duration().expect("duration is known");
        assert!(
            duration.as_millis().abs_diff(500) <= 20,
            "duration was {duration:?}"
        );

        let _ = std::fs::remove_file(path);
    }
}
