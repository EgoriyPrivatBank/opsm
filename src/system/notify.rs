//! Track-change notifications: Windows toast, Linux desktop notification.

/// Windows only shows toasts for a known AppUserModelID, so register ours in
/// the user hive once per start (no installer needed).
#[cfg(windows)]
pub fn register() {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
        RegCreateKeyExW, RegSetValueExW,
    };

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(Some(0)).collect()
    }

    unsafe fn set_string(key: HKEY, name: &str, value: &str) {
        let name = wide(name);
        let value = wide(value);
        // SAFETY: the key is open and the buffers are valid for the call.
        unsafe {
            let _ = RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr() as *const u8,
                (value.len() * 2) as u32,
            );
        }
    }

    let sub_key = wide(r"Software\Classes\AppUserModelId\OPSM");
    let mut key: HKEY = std::ptr::null_mut();

    // SAFETY: plain registry call with stack-owned buffers.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_key.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };

    if status != ERROR_SUCCESS {
        log::warn!("notification: cannot register app id ({status})");
        return;
    }

    // SAFETY: the key is valid until RegCloseKey below.
    unsafe {
        set_string(key, "DisplayName", "OPSM");

        if let Ok(executable) = std::env::current_exe() {
            set_string(key, "IconUri", &executable.to_string_lossy());
        }

        let _ = RegCloseKey(key);
    }
}

#[cfg(not(windows))]
pub fn register() {}

#[cfg(windows)]
pub fn show(title: &str, artist: &str, cover: Option<&std::path::Path>) -> Result<(), String> {
    use tauri_winrt_notification::{Duration, IconCrop, Toast};

    let mut toast = Toast::new("OPSM")
        .title(title)
        .text1(artist)
        .duration(Duration::Short);

    if let Some(cover) = cover {
        toast = toast.icon(cover, IconCrop::Square, "cover");
    }

    toast.show().map_err(|error| error.to_string())
}

#[cfg(not(windows))]
pub fn show(title: &str, artist: &str, cover: Option<&std::path::Path>) -> Result<(), String> {
    let mut notification = notify_rust::Notification::new();
    notification.summary(title).body(artist);

    if let Some(cover) = cover {
        notification.icon(&cover.to_string_lossy());
    }

    notification
        .show()
        .map(|_| ())
        .map_err(|error| error.to_string())
}
