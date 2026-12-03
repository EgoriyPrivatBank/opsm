//! Track weights for smart shuffle.

/// A skip counts only inside this window.
pub const SKIP_WINDOW: std::time::Duration = std::time::Duration::from_secs(30);

const MIN_WEIGHT: f64 = 0.02;
const NEUTRAL_WEIGHT: f64 = 1.0;

/// Skipping early makes a track rarer.
pub fn on_skip(weight: f64) -> f64 {
    (weight * 0.5).max(MIN_WEIGHT)
}

/// Finishing a track slowly brings it back, never above neutral.
pub fn on_finish(weight: f64) -> f64 {
    (weight * 1.05).min(NEUTRAL_WEIGHT)
}

/// Dislike drops the weight hard, but not to zero unless the mode says so.
pub fn on_dislike(weight: f64) -> f64 {
    (weight * 0.15).max(MIN_WEIGHT)
}

/// Weights drift back towards the neutral value over time so a bad day
/// does not hide a track forever.
pub fn restore(weight: f64, hours: f64) -> f64 {
    if hours <= 0.0 {
        return weight;
    }

    let pulled = weight + (1.0 - weight) * 0.01 * hours;

    if weight <= 1.0 {
        pulled.min(1.0)
    } else {
        pulled.max(1.0)
    }
}

/// Whether a stop in the first 30 seconds counts as a skip for `weight`.
pub fn is_skip(position: std::time::Duration, duration: std::time::Duration) -> bool {
    position < SKIP_WINDOW && position < duration
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn skip_halves_weight_and_never_reaches_zero() {
        assert_eq!(on_skip(1.0), 0.5);
        assert!(on_skip(0.01) >= MIN_WEIGHT);
    }

    #[test]
    fn finishing_raises_weight_up_to_the_cap() {
        assert!(on_finish(0.5) > 0.5);
        assert_eq!(on_finish(2.0), 1.0);
    }

    #[test]
    fn dislike_heavily_lowers_weight() {
        assert!(on_dislike(1.0) < 0.2);
        assert!(on_dislike(1.0) >= MIN_WEIGHT);
    }

    #[test]
    fn weights_recover_towards_one() {
        assert!(restore(0.1, 10.0) > 0.1);
        assert_eq!(restore(0.1, 100_000.0), 1.0);
        assert!(restore(1.5, 10.0) < 1.5);
        assert!(restore(1.5, 10.0) >= 1.0);
        assert_eq!(restore(0.5, 0.0), 0.5);
    }

    #[test]
    fn only_early_stops_count_as_skips() {
        assert!(is_skip(Duration::from_secs(5), Duration::from_secs(200)));
        assert!(!is_skip(Duration::from_secs(30), Duration::from_secs(200)));
        assert!(!is_skip(Duration::from_secs(20), Duration::from_secs(10)));
    }
}
