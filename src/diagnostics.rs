//! Action journal and crash artifacts.
//!
//! The journal records interface messages so a bug report can show what the
//! user did before a failure. See `openspec/changes/gui-testing`.

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub const RECENT_LIMIT: usize = 200;
pub const DETAIL_LIMIT: usize = 300;

static RECENT: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

fn recent_slot() -> &'static Mutex<VecDeque<String>> {
    RECENT.get_or_init(|| Mutex::new(VecDeque::with_capacity(RECENT_LIMIT)))
}

/// Journal that is always in debug builds and with `--log` in release builds.
pub fn logging_enabled() -> bool {
    cfg!(debug_assertions) || std::env::args().any(|argument| argument == "--log")
}

pub struct Journal {
    enabled: bool,
    file: Option<File>,
    recent: VecDeque<String>,
}

impl Journal {
    pub fn new(enabled: bool, path: PathBuf) -> Self {
        let file = if enabled {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .ok()
        } else {
            None
        };
        let mut journal = Self {
            enabled: file.is_some(),
            file,
            recent: VecDeque::with_capacity(RECENT_LIMIT),
        };

        if journal.enabled {
            journal.record(format!(
                "--- OPSM {} action journal ---",
                env!("CARGO_PKG_VERSION")
            ));
        }

        journal
    }

    pub fn disabled() -> Self {
        Self {
            enabled: false,
            file: None,
            recent: VecDeque::with_capacity(RECENT_LIMIT),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn record(&mut self, line: String) {
        if self.recent.len() == RECENT_LIMIT {
            self.recent.pop_front();
        }
        self.recent.push_back(line.clone());

        if let Ok(mut global) = recent_slot().lock() {
            if global.len() == RECENT_LIMIT {
                global.pop_front();
            }
            global.push_back(line.clone());
        }

        if let Some(file) = self.file.as_mut() {
            let _ = writeln!(file, "{line}");
            let _ = file.flush();
        }
    }

    pub fn record_message(&mut self, action: &str, detail: &str, size: iced::Size, theme: &str) {
        let line = format!(
            "{} size={}x{} theme={theme} action={action} detail={}",
            utc_timestamp(),
            size.width.round() as i32,
            size.height.round() as i32,
            clip_detail(detail),
        );
        self.record(line);
    }

    pub fn recent(&self) -> Vec<String> {
        self.recent.iter().cloned().collect()
    }
}

/// Messages that arrive many times per second and carry no user action.
pub fn is_noise(action: &str) -> bool {
    matches!(action, "Pump" | "Spectrum")
}

pub fn clip_detail(text: &str) -> String {
    text.chars().take(DETAIL_LIMIT).collect()
}

/// Replaces `X:\...\name.ext` fragments with `name.ext`.
pub fn shorten_paths(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = drive_path_start(rest) {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail
            .find(|symbol: char| symbol.is_whitespace() || "\"',;)]}".contains(symbol))
            .unwrap_or(tail.len());
        let segment = &tail[..end];
        let name = segment.rsplit(['\\', '/']).next().unwrap_or(segment);
        out.push_str(name);
        rest = &tail[end..];
    }

    out.push_str(rest);
    out
}

fn drive_path_start(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();

    (0..bytes.len().saturating_sub(2)).find(|&index| {
        bytes[index].is_ascii_alphabetic()
            && bytes[index + 1] == b':'
            && (bytes[index + 2] == b'\\' || bytes[index + 2] == b'/')
            && (index == 0 || !bytes[index - 1].is_ascii_alphanumeric())
    })
}

pub fn utc_timestamp() -> String {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = elapsed.as_secs();
    let days = seconds / 86_400;
    let in_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days as i64);

    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        in_day / 3_600,
        (in_day % 3_600) / 60,
        in_day % 60,
        elapsed.subsec_millis(),
    )
}

/// Days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = (shifted - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;

    (if month <= 2 { year + 1 } else { year }, month, day)
}

pub fn write_crash_report(
    directory: &Path,
    message: &str,
    location: &str,
    backtrace: &str,
    recent: &[String],
) -> Option<PathBuf> {
    std::fs::create_dir_all(directory).ok()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let path = directory.join(format!("crash-{stamp}.txt"));
    let mut file = File::create(&path).ok()?;

    writeln!(file, "OPSM {} crash report", env!("CARGO_PKG_VERSION")).ok()?;
    writeln!(file, "time: {}", utc_timestamp()).ok()?;
    writeln!(file, "location: {location}").ok()?;
    writeln!(file, "message: {message}").ok()?;
    writeln!(file, "\nbacktrace:\n{backtrace}").ok()?;

    let tail = &recent[recent.len().saturating_sub(RECENT_LIMIT)..];
    writeln!(file, "\nlast {} interface messages:", tail.len()).ok()?;
    for line in tail {
        writeln!(file, "{line}").ok()?;
    }

    Some(path)
}

/// Writes a crash report on panic, keeping the default stderr output.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|text| (*text).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| String::from("unknown panic"));
        let location = info
            .location()
            .map(|place| format!("{}:{}", place.file(), place.line()))
            .unwrap_or_default();
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        let recent: Vec<String> = recent_slot()
            .lock()
            .map(|guard| guard.iter().cloned().collect())
            .unwrap_or_default();

        let _ = write_crash_report(
            &crate::paths::data_dir(),
            &message,
            &location,
            &backtrace,
            &recent,
        );

        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_is_iso_utc() {
        let stamp = utc_timestamp();
        assert_eq!(stamp.len(), 24, "{stamp}");
        assert!(stamp.ends_with('Z'), "{stamp}");
        assert_eq!(stamp.as_bytes()[4], b'-');
        assert_eq!(stamp.as_bytes()[10], b'T');
        assert!(
            stamp[..19]
                .chars()
                .all(|c| c.is_ascii_digit() || c == '-' || c == 'T' || c == ':'),
            "{stamp}"
        );
    }

    #[test]
    fn path_shrinks_to_file_name() {
        assert_eq!(
            shorten_paths("opened D:\\Музыка\\Альбом\\Песня.flac now"),
            "opened Песня.flac now"
        );
        assert_eq!(
            shorten_paths("Playing \"D:/Music/AC-DC/Back In Black.mp3\""),
            "Playing \"Back In Black.mp3\""
        );
    }

    #[test]
    fn text_without_paths_is_unchanged() {
        assert_eq!(shorten_paths("PlayPause"), "PlayPause");
        assert_eq!(shorten_paths("a / b"), "a / b");
    }

    #[test]
    fn noise_actions_are_skipped() {
        assert!(is_noise("Pump"));
        assert!(is_noise("Spectrum"));
        assert!(!is_noise("PlayPause"));
    }

    #[test]
    fn recent_buffer_keeps_two_hundred() {
        let mut journal = Journal::disabled();
        for index in 0..250 {
            journal.record(format!("line {index}"));
        }

        assert_eq!(journal.recent().len(), 200);
        assert_eq!(journal.recent()[0], "line 50");
        assert_eq!(journal.recent()[199], "line 249");
    }

    #[test]
    fn record_message_formats_window_and_theme() {
        let mut journal = Journal::disabled();
        journal.record_message(
            "PlayPause",
            "PlayPause",
            iced::Size::new(1100.0, 680.0),
            "Фиолетовая ночь",
        );

        let line = &journal.recent()[0];
        assert!(line.contains("size=1100x680"), "{line}");
        assert!(line.contains("theme=Фиолетовая ночь"), "{line}");
        assert!(line.contains("action=PlayPause"), "{line}");
        assert!(line.ends_with('Z') || line.contains('Z'), "{line}");
    }

    #[test]
    fn detail_is_clipped() {
        let detail = clip_detail(&"x".repeat(400));
        assert_eq!(detail.chars().count(), DETAIL_LIMIT);
    }

    #[test]
    fn crash_report_holds_backtrace_and_tail() {
        let dir = std::env::temp_dir().join(format!("opsm-crash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let recent: Vec<String> = (0..250).map(|index| format!("line {index}")).collect();

        let path = write_crash_report(&dir, "boom", "src/app.rs:1", "trace-text", &recent)
            .expect("crash report");
        let text = std::fs::read_to_string(path).unwrap();

        assert!(text.contains("boom"), "{text}");
        assert!(text.contains("trace-text"), "{text}");
        assert!(text.contains("line 249"), "{text}");
        assert!(!text.contains("line 49\n"), "{text}");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
