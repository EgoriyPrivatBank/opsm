//! LRC lyrics: parsing and line lookup by playback position.

use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricLine {
    pub time: Duration,
    pub text: String,
}

/// Parses `[mm:ss.xx]` timestamps. Metadata tags like `[ar:...]` are ignored,
/// malformed lines are skipped instead of failing the whole file.
pub fn parse_lrc(source: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();

    for raw in source.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();

        while rest.starts_with('[') {
            let Some(end) = rest.find(']') else {
                break;
            };

            let tag = &rest[1..end];

            if let Some(time) = parse_timestamp(tag) {
                stamps.push(time);
            }

            rest = rest[end + 1..].trim_start();
        }

        if stamps.is_empty() || rest.is_empty() {
            continue;
        }

        for time in stamps {
            lines.push(LyricLine {
                time,
                text: rest.to_owned(),
            });
        }
    }

    lines.sort_by_key(|line| line.time);
    lines
}

/// Index of the line that is playing at `position`.
pub fn line_at(lines: &[LyricLine], position: Duration) -> Option<usize> {
    let mut current = None;

    for (index, line) in lines.iter().enumerate() {
        if line.time <= position {
            current = Some(index);
        } else {
            break;
        }
    }

    current
}

fn parse_timestamp(tag: &str) -> Option<Duration> {
    let (minutes, rest) = tag.split_once(':')?;
    let (seconds, fraction) = match rest.split_once('.') {
        Some((seconds, fraction)) => (seconds, fraction),
        None => (rest, ""),
    };

    let minutes: u64 = minutes.trim().parse().ok()?;
    let seconds: u64 = seconds.trim().parse().ok()?;

    if seconds >= 60 {
        return None;
    }

    let fraction_ms = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u64>().ok()? * 100,
        2 => fraction.parse::<u64>().ok()? * 10,
        3 => fraction.parse::<u64>().ok()?,
        _ => fraction[..3].parse::<u64>().ok()?,
    };

    Some(Duration::from_millis(
        minutes * 60_000 + seconds * 1_000 + fraction_ms,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ordered_lines_and_skips_metadata() {
        let source = "[ar:Artist]\n[00:02.50] Second\n[00:01.00]First\n";
        let lines = parse_lrc(source);

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "First");
        assert_eq!(lines[0].time, Duration::from_millis(1_000));
        assert_eq!(lines[1].time, Duration::from_millis(2_500));
    }

    #[test]
    fn expands_multiple_timestamps_per_line() {
        let source = "[00:01.00][00:05.00] Chorus\n";
        let lines = parse_lrc(source);

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].time, Duration::from_secs(1));
        assert_eq!(lines[1].time, Duration::from_secs(5));
        assert!(lines.iter().all(|line| line.text == "Chorus"));
    }

    #[test]
    fn skips_malformed_lines_instead_of_failing() {
        let source = "[00:01.00] Good\n[bad] line\n[00:99.00] Bad seconds\nplain text\n";
        let lines = parse_lrc(source);

        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "Good");
    }

    #[test]
    fn finds_current_line() {
        let lines = parse_lrc("[00:00.00]A\n[00:10.00]B\n[00:20.00]C\n");

        assert_eq!(line_at(&lines, Duration::from_secs(5)), Some(0));
        assert_eq!(line_at(&lines, Duration::from_secs(10)), Some(1));
        assert_eq!(line_at(&lines, Duration::from_secs(60)), Some(2));
        assert_eq!(line_at(&[], Duration::from_secs(1)), None);
    }
}
