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

/// How far the fade has run given the time left in the outgoing track.
pub fn fade_progress(remaining: Duration, fade: Duration) -> f32 {
    if fade.is_zero() {
        return 1.0;
    }

    (1.0 - remaining.as_secs_f32() / fade.as_secs_f32()).clamp(0.0, 1.0)
}

/// The fade window opens this early: never more than half of the outgoing
/// track. The engine opens the next track then and starts the ramp once the
/// shortened fade (which also depends on the next track) actually fits.
pub fn in_window(remaining: Duration, configured: Duration, total: Duration) -> bool {
    remaining <= configured.min(total / 2)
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

    #[test]
    fn fade_progress_runs_from_start_to_end() {
        assert_eq!(fade_progress(secs(30.0), secs(30.0)), 0.0);
        assert_eq!(fade_progress(secs(0.0), secs(30.0)), 1.0);
        assert!((fade_progress(secs(15.0), secs(30.0)) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn fade_progress_stays_zero_before_the_fade_window() {
        assert_eq!(fade_progress(secs(50.0), secs(30.0)), 0.0);
    }

    #[test]
    fn fade_progress_ends_immediately_without_a_fade() {
        assert_eq!(fade_progress(secs(5.0), Duration::ZERO), 1.0);
    }

    #[test]
    fn window_opens_at_the_configured_time_for_a_long_track() {
        assert!(in_window(secs(30.0), secs(30.0), secs(240.0)));
        assert!(!in_window(secs(30.1), secs(30.0), secs(240.0)));
    }

    #[test]
    fn window_opens_at_half_of_a_short_track() {
        assert!(in_window(secs(20.0), secs(30.0), secs(40.0)));
        assert!(!in_window(secs(20.1), secs(30.0), secs(40.0)));
    }
}
