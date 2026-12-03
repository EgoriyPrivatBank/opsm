//! Spectrum analyzer feeding the UI visualizer.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

const FFT_SIZE: usize = 512;
pub const BANDS: usize = 16;

/// 16 smoothed band levels in `0..=1`, shared with the UI.
pub struct Spectrum {
    levels: [AtomicU32; BANDS],
}

impl Spectrum {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            levels: std::array::from_fn(|_| AtomicU32::new(0.0f32.to_bits())),
        })
    }

    pub fn levels(&self) -> [f32; BANDS] {
        std::array::from_fn(|index| f32::from_bits(self.levels[index].load(Ordering::Relaxed)))
    }

    fn store(&self, levels: [f32; BANDS]) {
        for (slot, level) in self.levels.iter().zip(levels) {
            let previous = f32::from_bits(slot.load(Ordering::Relaxed));
            let next = level.max(previous * 0.86);
            slot.store(next.to_bits(), Ordering::Relaxed);
        }
    }
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            levels: std::array::from_fn(|_| AtomicU32::new(0.0f32.to_bits())),
        }
    }
}

pub struct Analyzer {
    spectrum: Arc<Spectrum>,
    samples: Vec<f32>,
    position: usize,
    sample_rate: f32,
    channels: usize,
    sum: f32,
}

impl Analyzer {
    pub fn new(spectrum: Arc<Spectrum>, sample_rate: f32, channels: usize) -> Self {
        Self {
            spectrum,
            samples: vec![0.0; FFT_SIZE],
            position: 0,
            sample_rate,
            channels: channels.max(1),
            sum: 0.0,
        }
    }

    pub fn push(&mut self, sample: f32, channel: usize) {
        self.sum += sample;

        if channel + 1 < self.channels {
            return;
        }

        let mono = self.sum / self.channels as f32;
        self.sum = 0.0;
        self.samples[self.position] = mono;
        self.position += 1;

        if self.position == FFT_SIZE {
            self.analyze();
            self.position = 0;
        }
    }

    fn analyze(&mut self) {
        let mut re = vec![0.0; FFT_SIZE];
        let mut im = vec![0.0; FFT_SIZE];

        for (index, sample) in self.samples.iter().enumerate() {
            let window =
                0.5 - 0.5 * (2.0 * std::f32::consts::PI * index as f32 / FFT_SIZE as f32).cos();
            re[index] = sample * window;
        }

        fft(&mut re, &mut im);

        let mut magnitudes = [0.0f32; FFT_SIZE / 2];

        for index in 0..FFT_SIZE / 2 {
            let magnitude = (re[index] * re[index] + im[index] * im[index]).sqrt();
            magnitudes[index] = magnitude * 2.0 / FFT_SIZE as f32;
        }

        let mut levels = [0.0f32; BANDS];
        let bin_hz = self.sample_rate / FFT_SIZE as f32;
        let max_hz = (self.sample_rate / 2.0).min(16_000.0);
        let min_hz = 40.0f32;

        for (band, level) in levels.iter_mut().enumerate() {
            let low = min_hz * (max_hz / min_hz).powf(band as f32 / BANDS as f32);
            let high = min_hz * (max_hz / min_hz).powf((band + 1) as f32 / BANDS as f32);
            let first = ((low / bin_hz).floor() as usize).max(1);
            let last = ((high / bin_hz).ceil() as usize).min(magnitudes.len() - 1);
            let peak = magnitudes[first..=last.max(first)]
                .iter()
                .copied()
                .fold(0.0, f32::max);
            let db = 20.0 * peak.max(1e-6).log10();

            *level = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
        }

        self.spectrum.store(levels);
    }
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let size = re.len();
    let mut j = 0;

    for i in 1..size {
        let mut bit = size >> 1;

        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }

        j ^= bit;

        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut length = 2;

    while length <= size {
        let angle = -2.0 * std::f32::consts::PI / length as f32;
        let step_re = angle.cos();
        let step_im = angle.sin();

        for start in (0..size).step_by(length) {
            let mut w_re = 1.0;
            let mut w_im = 0.0;

            for offset in 0..length / 2 {
                let even = start + offset;
                let odd = even + length / 2;

                let odd_re = re[odd] * w_re - im[odd] * w_im;
                let odd_im = re[odd] * w_im + im[odd] * w_re;

                re[odd] = re[even] - odd_re;
                im[odd] = im[even] - odd_im;
                re[even] += odd_re;
                im[even] += odd_im;

                let next_re = w_re * step_re - w_im * step_im;
                w_im = w_re * step_im + w_im * step_re;
                w_re = next_re;
            }
        }

        length <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_sine(frequency: f32) -> [f32; BANDS] {
        let spectrum = Spectrum::new();
        let mut analyzer = Analyzer::new(spectrum.clone(), 48_000.0, 1);

        for index in 0..FFT_SIZE * 2 {
            let sample =
                (2.0 * std::f32::consts::PI * frequency * index as f32 / 48_000.0).sin() * 0.5;
            analyzer.push(sample, 0);
        }

        spectrum.levels()
    }

    #[test]
    fn sine_lands_in_one_band() {
        let levels = feed_sine(440.0);
        let peak = levels
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .unwrap();

        assert!((5..=8).contains(&peak.0), "peak band {}", peak.0);
        assert!(*peak.1 > 0.5, "peak level {}", peak.1);
    }

    #[test]
    fn silence_is_flat() {
        let spectrum = Spectrum::new();
        let mut analyzer = Analyzer::new(spectrum.clone(), 48_000.0, 1);

        for _ in 0..FFT_SIZE * 2 {
            analyzer.push(0.0, 0);
        }

        assert!(spectrum.levels().iter().all(|level| *level < 0.01));
    }

    #[test]
    fn levels_are_smoothed_downward() {
        let spectrum = Spectrum::new();
        spectrum.store([1.0; BANDS]);
        spectrum.store([0.0; BANDS]);

        assert!(spectrum.levels().iter().all(|level| *level > 0.8));
    }
}
