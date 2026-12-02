//! Crossfade timing and gains.
//!
//! The engine plays each track in its own rodio `Player` connected to one mixer,
//! and ramps both volumes. This module owns the pure math so it can be tested
//! without an audio device.

use std::time::Duration;

/// Shortens the configured crossfade so a short track never has a fade longer
/// than half of its own duration.
pub fn fade_duration(previous: Duration, next: Duration, configured: Duration) -> Duration {
    if configured.is_zero() {
        return Duration::ZERO;
    }

    configured.min(previous / 2).min(next / 2)
}

/// Linear gains for outgoing and incoming tracks; their sum never exceeds 1,
/// so two correlated sources cannot clip.
pub fn gains(progress: f32) -> (f32, f32) {
    let progress = progress.clamp(0.0, 1.0);
    (1.0 - progress, progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(value: f32) -> Duration {
        Duration::from_secs_f32(value)
    }

    #[test]
    fn zero_disables_crossfade() {
        assert_eq!(
            fade_duration(secs(300.0), secs(300.0), Duration::ZERO),
            Duration::ZERO
        );
    }

    #[test]
    fn short_track_shrinks_fade() {
        // A 40 second track cannot fade for 30 seconds: half is 20.
        assert_eq!(
            fade_duration(secs(300.0), secs(40.0), secs(30.0)),
            secs(20.0)
        );
    }

    #[test]
    fn both_sides_limit_the_fade() {
        assert_eq!(
            fade_duration(secs(24.0), secs(300.0), secs(30.0)),
            secs(12.0)
        );
    }

    #[test]
    fn gains_never_exceed_one() {
        for step in 0..=10 {
            let (out, r#in) = gains(step as f32 / 10.0);
            assert!(out + r#in <= 1.0 + f32::EPSILON);
        }
    }

    #[test]
    fn gains_clamp_out_of_range_progress() {
        assert_eq!(gains(-1.0), (1.0, 0.0));
        assert_eq!(gains(2.0), (0.0, 1.0));
    }
}
