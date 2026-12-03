//! Track-change notifications: Windows toast, Linux desktop notification.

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
