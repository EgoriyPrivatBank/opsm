//! Game mode: detects a fullscreen game in the foreground and decides when to
//! pause interface load and background work.

/// Foreground window information gathered from the OS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreground {
    pub process: String,
    pub fullscreen: bool,
}

/// Lowercase executable name without a path or the `.exe` suffix.
pub fn normalize(name: &str) -> String {
    let name = name.rsplit(['\\', '/']).next().unwrap_or(name).trim();
    let name = name.to_ascii_lowercase();

    name.strip_suffix(".exe").map(str::to_owned).unwrap_or(name)
}

/// Desktop shell windows cover the screen too, but are never games.
const SHELL_PROCESSES: &[&str] = &[
    "explorer",
    "shellexperiencehost",
    "searchhost",
    "startmenuexperiencehost",
];

/// The black list wins over fullscreen, the white list wins over a windowed
/// application; everything else falls back to the fullscreen check.
pub fn is_game(process: &str, fullscreen: bool, white: &[String], black: &[String]) -> bool {
    let name = normalize(process);

    if name.is_empty() || SHELL_PROCESSES.contains(&name.as_str()) {
        return false;
    }

    if black.iter().any(|entry| normalize(entry) == name) {
        return false;
    }

    if white.iter().any(|entry| normalize(entry) == name) {
        return true;
    }

    fullscreen
}

/// Foreground process and whether its window covers the whole monitor.
#[cfg(windows)]
pub fn foreground() -> Option<Foreground> {
    use std::mem::{size_of, zeroed};

    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsZoomed,
    };

    // SAFETY: plain Win32 calls with stack-owned structures.
    unsafe {
        let window = GetForegroundWindow();

        if window.is_null() {
            return None;
        }

        let mut process_id = 0u32;
        GetWindowThreadProcessId(window, &mut process_id);

        if process_id == 0 || process_id == std::process::id() {
            return None;
        }

        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process_id);

        if process.is_null() {
            return None;
        }

        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let read = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length);
        let _ = CloseHandle(process);

        if read == 0 {
            return None;
        }

        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        let name = path.rsplit(['\\', '/']).next().unwrap_or(&path);

        let mut window_rect = zeroed();
        let mut monitor_info: MONITORINFO = zeroed();
        monitor_info.cbSize = size_of::<MONITORINFO>() as u32;
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        GetWindowRect(window, &mut window_rect);
        GetMonitorInfoW(monitor, &mut monitor_info);

        // The visible frame, not the invisible resize border.
        let mut frame: windows_sys::Win32::Foundation::RECT = zeroed();
        let frame_result = DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut frame as *mut _ as *mut core::ffi::c_void,
            size_of::<windows_sys::Win32::Foundation::RECT>() as u32,
        );
        let bounds = if frame_result == 0 {
            frame
        } else {
            window_rect
        };
        let monitor = monitor_info.rcMonitor;
        let fullscreen = IsIconic(window) == 0
            && IsZoomed(window) == 0
            && bounds.left.abs_diff(monitor.left) <= 2
            && bounds.top.abs_diff(monitor.top) <= 2
            && bounds.right.abs_diff(monitor.right) <= 2
            && bounds.bottom.abs_diff(monitor.bottom) <= 2;

        Some(Foreground {
            process: name.to_owned(),
            fullscreen,
        })
    }
}

/// Other platforms report nothing; game mode then works from the button.
#[cfg(not(windows))]
pub fn foreground() -> Option<Foreground> {
    None
}

/// Linux fallback: a white-listed process counts without a fullscreen check.
#[cfg(target_os = "linux")]
pub fn running_whitelisted(white: &[String]) -> bool {
    if white.is_empty() {
        return false;
    }

    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };

    entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .any(|pid| {
            std::fs::read_to_string(format!("/proc/{pid}/comm"))
                .map(|name| {
                    let name = name.trim();
                    white
                        .iter()
                        .any(|entry| normalize(entry) == normalize(name))
                })
                .unwrap_or(false)
        })
}

#[cfg(not(target_os = "linux"))]
pub fn running_whitelisted(_white: &[String]) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn blacklist_wins_over_fullscreen() {
        assert!(!is_game("chrome.exe", true, &[], &list(&["chrome.exe"])));
    }

    #[test]
    fn whitelist_forces_game_without_fullscreen() {
        assert!(is_game("game.exe", false, &list(&["game.exe"]), &[]));
    }

    #[test]
    fn fullscreen_unknown_app_is_a_game() {
        assert!(is_game("mystery.exe", true, &[], &[]));
        assert!(!is_game("notepad.exe", false, &[], &[]));
    }

    #[test]
    fn names_ignore_case_and_path() {
        assert!(is_game("C:\\Games\\Game.EXE", false, &list(&["game"]), &[]));
        assert!(!is_game(
            "C:\\Apps\\Game.exe",
            true,
            &[],
            &list(&["GAME.EXE"])
        ));
    }

    #[test]
    fn empty_process_is_not_a_game() {
        assert!(!is_game("", true, &[], &[]));
    }

    #[test]
    fn desktop_shell_is_never_a_game() {
        assert!(!is_game("explorer.exe", true, &[], &[]));
        assert!(!is_game("StartMenuExperienceHost.exe", true, &[], &[]));
    }
}
