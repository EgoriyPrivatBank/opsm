#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::path::PathBuf;

use opsm::audio::source::SUPPORTED_EXTENSIONS;
use opsm::system::single_instance::{self, Role};

fn main() -> iced::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // tiny-skia is the intended default, but iced 0.14 on Windows does not
    // present frames after the first one with softbuffer, so the UI freezes.
    // wgpu repaints correctly; switch back when iced fixes softbuffer.
    if env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: no other thread has been spawned yet.
        unsafe { env::set_var("ICED_BACKEND", "wgpu") };
    }

    let files = file_args();

    match single_instance::claim() {
        Role::Secondary => {
            // Another player is running: hand the files over and leave.
            let forwarded = single_instance::forward(&files);
            log::info!(
                "single instance: {} file(s) forwarded = {forwarded}",
                files.len()
            );
            Ok(())
        }
        Role::Primary(updates) => {
            let startup = files
                .iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect();
            opsm::app::run(updates, startup)
        }
    }
}

/// Audio files passed by the shell or the file manager.
fn file_args() -> Vec<PathBuf> {
    env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .map(|extension| {
                        SUPPORTED_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
                    })
                    .unwrap_or(false)
        })
        .collect()
}
