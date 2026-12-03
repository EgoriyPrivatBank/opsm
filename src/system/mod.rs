//! OS integration: tray, single instance, notifications, game mode.

#[cfg(windows)]
pub mod tray;

pub mod game_mode;
pub mod notify;
pub mod screen;
pub mod single_instance;

/// Tray menu commands and icon clicks forwarded to the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    PlayPause,
    Next,
    Previous,
    Show,
    Quit,
}

/// Text of the track item in the tray menu.
pub fn tray_menu_title(title: &str, artist: &str) -> String {
    let title = title.trim();
    let artist = artist.trim();

    match (artist.is_empty(), title.is_empty()) {
        (true, true) => String::from("—"),
        (true, false) => title.to_owned(),
        (false, true) => artist.to_owned(),
        (false, false) => format!("{artist} — {title}"),
    }
}

/// Non-Windows builds keep the same API without an icon; the window then
/// minimizes normally and the player keeps working.
#[cfg(not(windows))]
pub mod tray {
    use super::TrayCommand;

    pub struct Tray {
        pub commands: crossbeam_channel::Receiver<TrayCommand>,
    }

    impl Tray {
        pub fn set_title(&self, _title: String) {}
    }

    pub fn spawn() -> Option<Tray> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::tray_menu_title;

    #[test]
    fn tray_title_shows_artist_and_title() {
        assert_eq!(
            tray_menu_title("Solitude", "Candlemass"),
            "Candlemass — Solitude"
        );
    }

    #[test]
    fn tray_title_handles_missing_parts() {
        assert_eq!(tray_menu_title("Solitude", ""), "Solitude");
        assert_eq!(tray_menu_title("", "Candlemass"), "Candlemass");
        assert_eq!(tray_menu_title("  ", "  "), "—");
    }
}
