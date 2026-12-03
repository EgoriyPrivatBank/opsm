//! Ten-band equalizer on cascaded peaking biquads.

use std::f32::consts::PI;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::audio::visualizer::{Analyzer, Spectrum};
use rodio::Source;

pub const BANDS: [f32; 10] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

/// Built-in presets, gains in dB for [`BANDS`].
pub const PRESETS: [(&str, [f32; 10]); 7] = [
    ("Flat", [0.0; 10]),
    ("Rock", [5.0, 4.0, 2.0, -1.0, -2.0, 0.0, 2.0, 4.0, 5.0, 4.0]),
    ("Pop", [-1.0, 1.0, 3.0, 4.0, 3.0, 0.0, -1.0, -1.0, 1.0, 2.0]),
    ("Jazz", [4.0, 3.0, 1.0, 2.0, -1.0, -1.0, 0.0, 1.0, 3.0, 4.0]),
    (
        "Classical",
        [4.0, 3.0, 2.0, 1.0, -1.0, -1.0, 0.0, 2.0, 3.0, 4.0],
    ),
    (
        "Bass Boost",
        [8.0, 7.0, 5.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ),
    (
        "Vocal",
        [-2.0, -1.0, 0.0, 2.0, 4.0, 5.0, 4.0, 2.0, 0.0, -1.0],
    ),
];

#[derive(Debug, Clone, PartialEq)]
pub struct EqSettings {
    pub enabled: bool,
    pub gains: [f32; 10],
}

impl Default for EqSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            gains: [0.0; 10],
        }
    }
}

impl EqSettings {
    pub fn preset(name: &str) -> Option<[f32; 10]> {
        PRESETS
            .iter()
            .find(|(preset, _)| preset.eq_ignore_ascii_case(name))
            .map(|(_, gains)| *gains)
    }
}

/// Settings shared with the audio thread through atomics.
pub struct EqShared {
    enabled: AtomicBool,
    gains: [AtomicU32; 10],
    version: AtomicU64,
}

impl EqShared {
    pub fn new(settings: &EqSettings) -> Arc<Self> {
        let shared = Self {
            enabled: AtomicBool::new(settings.enabled),
            gains: std::array::from_fn(|index| AtomicU32::new(settings.gains[index].to_bits())),
            version: AtomicU64::new(1),
        };

        Arc::new(shared)
    }

    pub fn set(&self, settings: &EqSettings) {
        for (slot, gain) in self.gains.iter().zip(settings.gains) {
            slot.store(gain.to_bits(), Ordering::Relaxed);
        }

        self.enabled.store(settings.enabled, Ordering::Relaxed);
        self.version.fetch_add(1, Ordering::Relaxed);
    }

    fn snapshot(&self) -> EqSettings {
        EqSettings {
            enabled: self.enabled.load(Ordering::Relaxed),
            gains: std::array::from_fn(|index| {
                f32::from_bits(self.gains[index].load(Ordering::Relaxed))
            }),
        }
    }

    fn version(&self) -> u64 {
        self.version.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Copy)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    /// RBJ cookbook peaking EQ.
    fn peaking(sample_rate: f32, frequency: f32, gain_db: f32) -> Self {
        let amplitude = 10f32.powf(gain_db / 40.0);
        let omega = 2.0 * PI * frequency / sample_rate;
        let alpha = omega.sin() / (2.0 * 1.41);
        let cos = omega.cos();

        let b0 = 1.0 + alpha * amplitude;
        let b1 = -2.0 * cos;
        let b2 = 1.0 - alpha * amplitude;
        let a0 = 1.0 + alpha / amplitude;
        let a1 = -2.0 * cos;
        let a2 = 1.0 - alpha / amplitude;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let output = self.b0 * input + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;

        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = output;

        output
    }
}

pub struct Equalizer {
    sample_rate: f32,
    channels: Vec<[Biquad; 10]>,
    enabled: bool,
}

impl Equalizer {
    pub fn new(channels: usize, sample_rate: f32) -> Self {
        Self {
            sample_rate,
            channels: vec![[Biquad::identity(); 10]; channels.max(1)],
            enabled: false,
        }
    }

    fn update(&mut self, settings: &EqSettings) {
        self.enabled = settings.enabled;

        for filters in &mut self.channels {
            for (index, frequency) in BANDS.iter().enumerate() {
                let state = filters[index];
                filters[index] =
                    Biquad::peaking(self.sample_rate, *frequency, settings.gains[index]);
                filters[index].x1 = state.x1;
                filters[index].x2 = state.x2;
                filters[index].y1 = state.y1;
                filters[index].y2 = state.y2;
            }
        }
    }

    fn process(&mut self, sample: f32, channel: usize) -> f32 {
        if !self.enabled {
            return sample;
        }

        let index = channel % self.channels.len();
        let filters = &mut self.channels[index];
        let mut output = sample;

        for filter in filters.iter_mut() {
            output = filter.process(output);
        }

        output
    }
}

/// Wraps a decoded source: equalizes it and feeds the spectrum analyzer.
pub struct EqualizerSource<S> {
    inner: S,
    shared: Arc<EqShared>,
    equalizer: Equalizer,
    version: u64,
    channel: usize,
    channels: usize,
    analyzer: Analyzer,
}

impl<S: Source + Send> EqualizerSource<S> {
    pub fn new(inner: S, shared: Arc<EqShared>, spectrum: Arc<Spectrum>) -> Self {
        let channels = inner.channels().get() as usize;
        let sample_rate = inner.sample_rate().get() as f32;
        let settings = shared.snapshot();
        let mut equalizer = Equalizer::new(channels, sample_rate);
        equalizer.update(&settings);

        Self {
            inner,
            version: shared.version(),
            shared: shared.clone(),
            equalizer,
            channel: 0,
            channels: channels.max(1),
            analyzer: Analyzer::new(spectrum, sample_rate, channels.max(1)),
        }
    }
}

impl<S: Source + Send> Iterator for EqualizerSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = self.inner.next()?;
        let version = self.shared.version();

        if version != self.version {
            self.equalizer.update(&self.shared.snapshot());
            self.version = version;
        }

        let channel = self.channel;
        self.channel = (self.channel + 1) % self.channels;
        let output = self.equalizer.process(sample, channel);

        self.analyzer.push(output, channel);

        Some(output)
    }
}

impl<S: Source + Send> Source for EqualizerSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> rodio::ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, position: std::time::Duration) -> Result<(), rodio::source::SeekError> {
        self.inner.try_seek(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_rms(gain_db: f32, enabled: bool) -> f32 {
        let mut settings = EqSettings {
            enabled,
            gains: [0.0; 10],
        };
        settings.gains[5] = gain_db;

        let mut equalizer = Equalizer::new(1, 48_000.0);
        equalizer.update(&settings);

        let mut sum = 0.0;
        let mut count = 0;

        for index in 0..48_000 {
            let sample = (2.0 * PI * 1000.0 * index as f32 / 48_000.0).sin() * 0.25;
            let output = equalizer.process(sample, 0);

            if index > 4_800 {
                sum += output * output;
                count += 1;
            }
        }

        (sum / count as f32).sqrt()
    }

    #[test]
    fn boost_raises_level_at_band_frequency() {
        let flat = sine_rms(0.0, true);
        let boosted = sine_rms(6.0, true);

        assert!(boosted > flat * 1.6, "flat {flat}, boosted {boosted}");
    }

    #[test]
    fn bypass_keeps_signal_unchanged() {
        let flat = sine_rms(0.0, false);
        let bypassed = sine_rms(9.0, false);

        assert!((flat - bypassed).abs() < f32::EPSILON);
    }

    #[test]
    fn presets_have_ten_bands_and_differ() {
        for (_, gains) in PRESETS {
            assert_eq!(gains.len(), 10);
        }

        assert_ne!(
            EqSettings::preset("Rock").unwrap(),
            EqSettings::preset("Bass Boost").unwrap()
        );
        assert!(EqSettings::preset("Rock").is_some());
        assert!(EqSettings::preset("Nope").is_none());
    }

    #[test]
    fn shared_settings_update_enabled_state() {
        let shared = EqShared::new(&EqSettings::default());
        assert!(!shared.snapshot().enabled);

        let mut settings = EqSettings {
            enabled: true,
            gains: [0.0; 10],
        };
        settings.gains[0] = -3.0;
        shared.set(&settings);

        let snapshot = shared.snapshot();
        assert!(snapshot.enabled);
        assert_eq!(snapshot.gains[0], -3.0);
    }

    #[test]
    fn wrapped_source_feeds_spectrum() {
        let spectrum = Spectrum::new();
        let shared = EqShared::new(&EqSettings::default());
        let mut source = EqualizerSource::new(
            rodio::source::SineWave::new(440.0),
            shared,
            spectrum.clone(),
        );

        for _ in 0..4096 {
            let _ = source.next();
        }

        assert!(
            spectrum.levels().iter().any(|level| *level > 0.3),
            "spectrum stayed flat: {:?}",
            spectrum.levels()
        );
    }

    /// The player seeks the equalizer wrapper; without delegation every seek
    /// fails with "not supported", so the crossfade cannot be resumed either.
    #[test]
    fn wrapped_source_seeks() {
        use std::time::Duration;

        let path = std::env::temp_dir().join(format!("opsm-seek-{}.wav", std::process::id()));
        write_wav(&path);
        let decoded = crate::audio::source::open(&path).expect("open test wav");
        let shared = EqShared::new(&EqSettings::default());
        let mut source = EqualizerSource::new(decoded, shared, Spectrum::new());

        assert!(
            source.try_seek(Duration::from_millis(500)).is_ok(),
            "seek must reach the decoder"
        );

        let _ = std::fs::remove_file(path);
    }

    fn write_wav(path: &std::path::Path) {
        use std::io::Write;

        let rate = 8_000u32;
        let samples = rate * 2;
        let data_size = samples * 2;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&rate.to_le_bytes());
        bytes.extend_from_slice(&(rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_size.to_le_bytes());
        bytes.extend_from_slice(&vec![0u8; data_size as usize]);

        let mut file = std::fs::File::create(path).expect("create test wav");
        file.write_all(&bytes).expect("write test wav");
    }
}
