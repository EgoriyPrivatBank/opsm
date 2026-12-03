//! User settings stored in TOML next to the database.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::paths;

/// Upper bound for the crossfade slider and for hand-edited settings.
pub const MAX_CROSSFADE_SECS: u32 = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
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
        }
    }
}

impl Settings {
    pub fn eq_array(&self) -> [f32; 10] {
        let mut gains = [0.0; 10];

        for (slot, value) in gains.iter_mut().zip(self.eq_gains.iter()) {
            *slot = *value;
        }

        gains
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
}
