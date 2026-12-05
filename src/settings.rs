//! User settings stored in TOML next to the database.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::paths;

/// Upper bound for the crossfade slider and for hand-edited settings.
pub const MAX_CROSSFADE_SECS: u32 = 30;

/// Window size used on the first launch and when saved values are unusable.
pub const DEFAULT_WINDOW_WIDTH: f32 = 1180.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 740.0;
/// Smallest window size; matches the window manager minimum.
pub const MIN_WINDOW_WIDTH: f32 = 900.0;
pub const MIN_WINDOW_HEIGHT: f32 = 560.0;
/// Anything above this is treated as corrupt, not as a real window.
const MAX_WINDOW_SIZE: f32 = 16_384.0;

/// Window geometry to open with, after corrupt and off-screen values are dropped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RestoredWindow {
    pub width: f32,
    pub height: f32,
    pub position: Option<(f32, f32)>,
    pub maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// User settings persisted in `settings.toml`.
#[serde(default)]
pub struct Settings {
    pub folders: Vec<PathBuf>,
    pub language: String,
    pub hotkeys: bool,
    pub volume: f32,
    /// `less` plays disliked tracks rarely, `exclude` keeps them out of shuffle.
    pub dislike_mode: String,
    pub eq_enabled: bool,
    pub eq_gains: Vec<f32>,
    pub eq_presets: BTreeMap<String, Vec<f32>>,
    /// Crossfade length in seconds; zero disables it.
    pub crossfade_secs: u32,
    /// Minimizing the window sends the player to the tray by default.
    pub tray_on_minimize: bool,
    /// Programs that always switch the player into game mode.
    pub game_white_list: Vec<String>,
    /// Programs that never switch the player into game mode.
    pub game_black_list: Vec<String>,
    /// Track-change notifications; off by default.
    pub notifications: bool,
    /// File stem of the selected theme.
    pub theme: String,
    /// Graphics backend chosen before iced starts: `wgpu` or `tiny-skia`.
    pub renderer: String,
    /// Remembered window size in logical pixels.
    pub window_width: f32,
    pub window_height: f32,
    /// Remembered window position; absent when the platform cannot report it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_x: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_y: Option<f32>,
    /// Whether the window was maximized when it was closed.
    pub window_maximized: bool,
}

/// Splits a comma-separated list of process names typed in the settings.
pub fn parse_process_list(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            folders: Vec::new(),
            language: String::from("ru"),
            hotkeys: true,
            volume: 0.7,
            dislike_mode: String::from("less"),
            eq_enabled: false,
            eq_gains: vec![0.0; 10],
            eq_presets: BTreeMap::new(),
            crossfade_secs: MAX_CROSSFADE_SECS,
            tray_on_minimize: true,
            game_white_list: Vec::new(),
            game_black_list: Vec::new(),
            notifications: false,
            theme: String::from("violet-night"),
            renderer: String::from("wgpu"),
            window_width: DEFAULT_WINDOW_WIDTH,
            window_height: DEFAULT_WINDOW_HEIGHT,
            window_x: None,
            window_y: None,
            window_maximized: false,
        }
    }
}

/// A size that is finite and fits a real window; otherwise the default is used.
fn sane_window_size(width: f32, height: f32) -> Option<(f32, f32)> {
    let width_ok = width.is_finite() && (MIN_WINDOW_WIDTH..=MAX_WINDOW_SIZE).contains(&width);
    let height_ok = height.is_finite() && (MIN_WINDOW_HEIGHT..=MAX_WINDOW_SIZE).contains(&height);

    (width_ok && height_ok).then_some((width, height))
}

impl Settings {
    pub fn eq_array(&self) -> [f32; 10] {
        let mut gains = [0.0; 10];

        for (slot, value) in gains.iter_mut().zip(self.eq_gains.iter()) {
            *slot = *value;
        }

        gains
    }

    /// Geometry to open with; a position no longer on any screen is dropped.
    pub fn window_restore(&self, on_screen: impl Fn(f32, f32) -> bool) -> RestoredWindow {
        let (width, height) = sane_window_size(self.window_width, self.window_height)
            .unwrap_or((DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT));
        let position = match (self.window_x, self.window_y) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() && on_screen(x, y) => Some((x, y)),
            _ => None,
        };

        RestoredWindow {
            width,
            height,
            position,
            maximized: self.window_maximized,
        }
    }

    /// Stores the current window; a minimized or maximized window keeps the
    /// normal size so it can be restored later. The maximized flag is stored in
    /// every case: winit reports it from the last `WM_SIZE`, and quitting while
    /// minimized must not leave a stale flag for the next start.
    pub fn remember_window(
        &mut self,
        width: f32,
        height: f32,
        position: Option<(f32, f32)>,
        maximized: bool,
        minimized: bool,
    ) {
        self.window_maximized = maximized;

        if minimized || maximized {
            return;
        }

        if let Some((width, height)) = sane_window_size(width, height) {
            self.window_width = width;
            self.window_height = height;
        }

        (self.window_x, self.window_y) =
            match position.filter(|(x, y)| x.is_finite() && y.is_finite()) {
                Some((x, y)) => (Some(x), Some(y)),
                None => (None, None),
            };
    }
}

fn file() -> PathBuf {
    paths::data_dir().join("settings.toml")
}

pub fn load() -> Settings {
    let Ok(raw) = std::fs::read_to_string(file()) else {
        return Settings::default();
    };

    match toml::from_str::<Settings>(&raw) {
        Ok(mut settings) => {
            settings.crossfade_secs = settings.crossfade_secs.min(MAX_CROSSFADE_SECS);

            if settings.renderer != "wgpu" && settings.renderer != "tiny-skia" {
                settings.renderer = String::from("wgpu");
            }

            settings
        }
        Err(error) => {
            log::warn!("settings: cannot parse {}: {error}", file().display());
            Settings::default()
        }
    }
}

pub fn save(settings: &Settings) {
    let path = file();

    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    match toml::to_string_pretty(settings) {
        Ok(raw) => {
            if let Err(error) = std::fs::write(&path, raw) {
                log::warn!("settings: cannot write {}: {error}", path.display());
            }
        }
        Err(error) => log::warn!("settings: cannot serialize: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_list_ignores_blanks_and_spaces() {
        assert_eq!(
            parse_process_list("chrome.exe, Firefox ,, game"),
            vec!["chrome.exe", "Firefox", "game"]
        );
        assert!(parse_process_list("  ").is_empty());
    }

    fn windowed(width: f32, height: f32, x: f32, y: f32) -> Settings {
        Settings {
            window_width: width,
            window_height: height,
            window_x: Some(x),
            window_y: Some(y),
            ..Settings::default()
        }
    }

    #[test]
    fn default_window_has_no_remembered_geometry() {
        assert_eq!(
            Settings::default().window_restore(|_, _| true),
            RestoredWindow {
                width: 1180.0,
                height: 740.0,
                position: None,
                maximized: false,
            }
        );
    }

    #[test]
    fn valid_saved_geometry_is_restored() {
        let restored =
            windowed(1280.0, 800.0, 40.0, -20.0).window_restore(|x, y| x == 40.0 && y == -20.0);

        assert_eq!(restored.position, Some((40.0, -20.0)));
        assert_eq!((restored.width, restored.height), (1280.0, 800.0));
    }

    #[test]
    fn off_screen_position_is_dropped_and_size_kept() {
        let restored = windowed(1000.0, 620.0, 5000.0, 300.0).window_restore(|x, _| x < 4000.0);

        assert_eq!(restored.position, None);
        assert_eq!((restored.width, restored.height), (1000.0, 620.0));
    }

    #[test]
    fn corrupt_size_falls_back_to_default() {
        for (width, height) in [
            (f32::NAN, 700.0),
            (f32::INFINITY, 700.0),
            (10.0, 700.0),
            (5000.0, 50.0),
        ] {
            let restored = Settings {
                window_width: width,
                window_height: height,
                ..Settings::default()
            }
            .window_restore(|_, _| true);

            assert_eq!((restored.width, restored.height), (1180.0, 740.0));
        }
    }

    #[test]
    fn half_position_is_ignored() {
        let settings = Settings {
            window_x: Some(10.0),
            window_y: None,
            ..Settings::default()
        };

        assert_eq!(settings.window_restore(|_, _| true).position, None);
    }

    #[test]
    fn maximized_state_is_restored() {
        let settings = Settings {
            window_maximized: true,
            ..Settings::default()
        };

        assert!(settings.window_restore(|_, _| true).maximized);
    }

    #[test]
    fn position_unknown_on_wayland_keeps_size() {
        let settings = Settings {
            window_width: 1000.0,
            window_height: 600.0,
            window_x: None,
            window_y: None,
            ..Settings::default()
        };
        let restored = settings.window_restore(|_, _| true);

        assert_eq!(restored.position, None);
        assert_eq!((restored.width, restored.height), (1000.0, 600.0));
    }

    #[test]
    fn remember_window_saves_normal_geometry() {
        let mut settings = Settings::default();

        settings.remember_window(1280.0, 800.0, Some((64.0, 32.0)), false, false);

        assert_eq!(
            (settings.window_width, settings.window_height),
            (1280.0, 800.0)
        );
        assert_eq!(
            (settings.window_x, settings.window_y),
            (Some(64.0), Some(32.0))
        );
        assert!(!settings.window_maximized);
    }

    #[test]
    fn window_maximized_quit() {
        // Quitting while the window is minimized must still record whether it
        // was maximized; otherwise the next start trusts a stale flag.
        let mut settings = windowed(1200.0, 700.0, 10.0, 10.0);
        settings.window_maximized = true;

        settings.remember_window(160.0, 28.0, Some((0.0, 900.0)), false, true);

        assert!(!settings.window_maximized);
        assert_eq!(
            (settings.window_width, settings.window_height),
            (1200.0, 700.0)
        );
        assert_eq!(
            (settings.window_x, settings.window_y),
            (Some(10.0), Some(10.0))
        );
    }

    #[test]
    fn remember_window_skips_minimized_geometry() {
        let mut settings = windowed(1200.0, 700.0, 10.0, 10.0);
        settings.window_maximized = true;

        settings.remember_window(160.0, 28.0, Some((0.0, 900.0)), false, true);

        assert_eq!(
            (settings.window_width, settings.window_height),
            (1200.0, 700.0)
        );
        assert_eq!(
            (settings.window_x, settings.window_y),
            (Some(10.0), Some(10.0))
        );
        assert!(!settings.window_maximized);
    }

    #[test]
    fn remember_window_keeps_size_when_maximized() {
        let mut settings = windowed(1200.0, 700.0, 10.0, 10.0);

        settings.remember_window(1920.0, 1040.0, Some((0.0, 0.0)), true, false);

        assert_eq!(
            (settings.window_width, settings.window_height),
            (1200.0, 700.0)
        );
        assert_eq!(
            (settings.window_x, settings.window_y),
            (Some(10.0), Some(10.0))
        );
        assert!(settings.window_maximized);
    }

    #[test]
    fn remember_window_clears_position_when_unavailable() {
        let mut settings = windowed(1200.0, 700.0, 10.0, 10.0);

        settings.remember_window(1200.0, 700.0, None, false, false);

        assert_eq!((settings.window_x, settings.window_y), (None, None));
    }

    #[test]
    fn remember_window_ignores_corrupt_size() {
        let mut settings = windowed(1200.0, 700.0, 10.0, 10.0);

        settings.remember_window(f32::NAN, 0.0, None, false, false);

        assert_eq!(
            (settings.window_width, settings.window_height),
            (1200.0, 700.0)
        );
    }

    #[test]
    fn unknown_position_is_not_written_to_toml() {
        let text = toml::to_string_pretty(&Settings::default()).unwrap();

        assert!(!text.contains("window_x"));
        assert!(!text.contains("window_y"));
        assert!(text.contains("window_width"));
    }

    #[test]
    fn window_geometry_round_trips_through_toml() {
        let settings = Settings {
            window_width: 1000.0,
            window_height: 620.0,
            window_x: Some(-40.0),
            window_y: Some(12.0),
            window_maximized: true,
            ..Settings::default()
        };

        let parsed: Settings = toml::from_str(&toml::to_string_pretty(&settings).unwrap()).unwrap();

        assert_eq!(parsed.window_width, 1000.0);
        assert_eq!(parsed.window_height, 620.0);
        assert_eq!(
            (parsed.window_x, parsed.window_y),
            (Some(-40.0), Some(12.0))
        );
        assert!(parsed.window_maximized);
    }

    #[test]
    fn renderer_defaults_to_gpu() {
        assert_eq!(Settings::default().renderer, "wgpu");
    }
}
