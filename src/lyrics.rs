//! LRC lyrics: parsing and line lookup by playback position.

use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricLine {
    pub time: Duration,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyricsSource {
    Manual,
    Sidecar,
    Tag,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LyricsDoc {
    pub lines: Vec<LyricLine>,
    pub plain: Option<String>,
    pub source: Option<LyricsSource>,
}

impl LyricsDoc {
    pub fn has_text(&self) -> bool {
        !self.lines.is_empty()
            || self
                .plain
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty())
    }
}

/// Manual file first, then a valid `<track>.lrc` next to it, then tag text.
pub fn load(track: &Path, manual: Option<&Path>) -> LyricsDoc {
    if let Some(path) = manual
        && let Ok(raw) = std::fs::read_to_string(path)
    {
        // A chosen file is authoritative even when it has no valid lines.
        return from_lrc(&raw, LyricsSource::Manual);
    }

    let sidecar = track.with_extension("lrc");

    if sidecar != track
        && let Ok(raw) = std::fs::read_to_string(&sidecar)
    {
        let doc = from_lrc(&raw, LyricsSource::Sidecar);

        if !doc.lines.is_empty() {
            return doc;
        }
    }

    match crate::library::tags::lyrics(track) {
        Some((synced, plain)) => from_tag(synced, plain),
        None => LyricsDoc::default(),
    }
}

fn from_lrc(raw: &str, source: LyricsSource) -> LyricsDoc {
    LyricsDoc {
        lines: parse_lrc(raw),
        plain: None,
        source: Some(source),
    }
}

/// A tag may hold LRC or plain text; any synced candidate wins over plain text.
pub fn from_tag(lyrics: Option<String>, unsync: Option<String>) -> LyricsDoc {
    let candidates: Vec<String> = [lyrics, unsync]
        .into_iter()
        .flatten()
        .filter(|text| !text.trim().is_empty())
        .collect();

    for candidate in &candidates {
        let lines = parse_lrc(candidate);

        if !lines.is_empty() {
            return LyricsDoc {
                lines,
                plain: None,
                source: Some(LyricsSource::Tag),
            };
        }
    }

    match candidates.into_iter().next() {
        Some(text) => LyricsDoc {
            lines: Vec::new(),
            plain: Some(text),
            source: Some(LyricsSource::Tag),
        },
        None => LyricsDoc::default(),
    }
}

/// Parses `[mm:ss.xx]` timestamps. Metadata tags like `[ar:...]` are ignored,
/// malformed lines are skipped instead of failing the whole file, and a global
/// `[offset:...]` shifts every line.
pub fn parse_lrc(source: &str) -> Vec<LyricLine> {
    let source = source.trim_start_matches('\u{feff}');
    let offset = source.lines().find_map(parse_offset).unwrap_or(0);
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
                time: shift(time, offset),
                text: rest.to_owned(),
            });
        }
    }

    lines.sort_by_key(|line| line.time);
    lines
}

fn shift(time: Duration, offset_ms: i64) -> Duration {
    let millis = time.as_millis() as i128 + offset_ms as i128;

    Duration::from_millis(millis.max(0) as u64)
}

fn parse_offset(raw: &str) -> Option<i64> {
    let inner = raw.trim().strip_prefix('[')?.split_once(']')?.0;
    let (key, value) = inner.split_once(':')?;

    if !key.trim().eq_ignore_ascii_case("offset") {
        return None;
    }

    value.trim().parse().ok()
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

    let fraction_ms = if fraction.is_empty() {
        0
    } else {
        let digits: String = fraction.chars().take(3).collect();
        let value: u64 = digits.parse().ok()?;

        match digits.chars().count() {
            1 => value * 100,
            2 => value * 10,
            _ => value,
        }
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
    fn ignores_byte_order_mark_before_first_timestamp() {
        let lines = parse_lrc("\u{feff}[00:01.00]First\n[00:02.00]Second\n");

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "First");
    }

    #[test]
    fn applies_offset_to_every_line() {
        let lines = parse_lrc("[offset:500]\n[00:10.00]Late\n");

        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].time, Duration::from_millis(10_500));
    }

    #[test]
    fn non_ascii_fraction_is_skipped_without_panicking() {
        let lines = parse_lrc("[00:10.12é]Broken\n[00:10.12]Fine\n");

        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "Fine");
    }

    #[test]
    fn finds_current_line() {
        let lines = parse_lrc("[00:00.00]A\n[00:10.00]B\n[00:20.00]C\n");

        assert_eq!(line_at(&lines, Duration::from_secs(5)), Some(0));
        assert_eq!(line_at(&lines, Duration::from_secs(10)), Some(1));
        assert_eq!(line_at(&lines, Duration::from_secs(60)), Some(2));
        assert_eq!(line_at(&[], Duration::from_secs(1)), None);
    }

    #[test]
    fn manual_file_wins_and_missing_manual_falls_back() {
        let directory = std::env::temp_dir().join(format!("opsm-lyrics-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let track = directory.join("song.mp3");
        let sidecar = directory.join("song.lrc");
        let manual = directory.join("custom.lrc");

        std::fs::write(&sidecar, "[00:01.00]Sidecar\n").unwrap();
        std::fs::write(&manual, "[00:01.00]Manual\n").unwrap();

        let doc = load(&track, Some(&manual));
        assert_eq!(doc.source, Some(LyricsSource::Manual));
        assert_eq!(doc.lines[0].text, "Manual");

        let doc = load(&track, Some(&directory.join("gone.lrc")));
        assert_eq!(doc.source, Some(LyricsSource::Sidecar));
        assert_eq!(doc.lines[0].text, "Sidecar");

        let doc = load(&track, None);
        assert_eq!(doc.source, Some(LyricsSource::Sidecar));

        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn tag_text_is_plain_without_timestamps() {
        let doc = from_tag(Some(String::from("First line\nSecond line")), None);

        assert!(doc.lines.is_empty());
        assert_eq!(doc.plain.as_deref(), Some("First line\nSecond line"));
        assert!(doc.has_text());
    }

    #[test]
    fn synced_tag_wins_over_plain_tag() {
        let doc = from_tag(
            Some(String::from("Plain first\nPlain second")),
            Some(String::from("[00:02.00]Synced\n")),
        );

        assert_eq!(doc.lines.len(), 1);
        assert_eq!(doc.lines[0].text, "Synced");
        assert!(doc.plain.is_none());
    }

    #[test]
    fn tag_lrc_is_synced() {
        let doc = from_tag(None, Some(String::from("[00:02.00]Tag line\n")));

        assert_eq!(doc.lines.len(), 1);
        assert_eq!(doc.lines[0].text, "Tag line");
        assert!(doc.plain.is_none());
    }

    #[test]
    fn missing_lyrics_is_empty() {
        let doc = from_tag(None, None);

        assert!(!doc.has_text());
        assert_eq!(doc.source, None);
    }
}
