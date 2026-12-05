//! Точка входа OPSM.
//!
//! Настраивает журнал и обработчик паник, выбирает графический бэкенд,
//! разрешает единственный экземпляр приложения и запускает iced-программу.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::path::PathBuf;

use crossbeam_channel::Receiver;
use opsm::audio::source::SUPPORTED_EXTENSIONS;
use opsm::system::single_instance::{self, Role};

fn main() -> iced::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    opsm::diagnostics::install_panic_hook();

    // The backend must be chosen before iced starts. `wgpu` is the default:
    // iced 0.14 on Windows does not present frames after the first one with
    // softbuffer, so the CPU renderer is an explicit opt-in that may freeze.
    apply_renderer();

    let files = file_args();

    match single_instance::claim() {
        Role::Secondary => {
            if single_instance::forward(&files) {
                log::info!("single instance: {} file(s) forwarded", files.len());
                return Ok(());
            }

            // The owner disappeared between the check and the write.
            log::warn!("single instance: forward failed, starting a new instance");

            match single_instance::claim() {
                Role::Primary(updates) => run_primary(updates, files),
                Role::Secondary => Ok(()),
            }
        }
        Role::Primary(updates) => run_primary(updates, files),
    }
}

fn run_primary(updates: Receiver<Vec<String>>, files: Vec<PathBuf>) -> iced::Result {
    let startup = files
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();

    opsm::app::run(updates, startup)
}

/// Sets `ICED_BACKEND` unless the environment already chose a backend. On
/// Windows the GPU backend is forced: the CPU one freezes after the first frame.
fn apply_renderer() {
    if env::var_os("ICED_BACKEND").is_some() {
        return;
    }

    let backend = if cfg!(windows) {
        // iced 0.14 does not present frames with softbuffer on Windows, so the
        // CPU backend is not offered in the interface there: the window would
        // freeze after the first frame.
        "wgpu"
    } else {
        match opsm::settings::load().renderer.as_str() {
            "tiny-skia" => "tiny-skia",
            _ => "wgpu",
        }
    };

    // SAFETY: no other thread has been spawned yet.
    unsafe { env::set_var("ICED_BACKEND", backend) };
}

/// Audio files passed by the shell or the file manager, made absolute.
fn file_args() -> Vec<PathBuf> {
    let current = env::current_dir().ok();

    env::args_os()
        .skip(1)
        .filter_map(|argument| file_argument(&argument, current.as_deref()))
        .collect()
}

fn file_argument(argument: &std::ffi::OsStr, current: Option<&std::path::Path>) -> Option<PathBuf> {
    if argument == "--log" {
        return None;
    }

    let path = PathBuf::from(argument);
    let path = if path.is_absolute() {
        path
    } else {
        current?.join(path)
    };

    let supported = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| SUPPORTED_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
        .unwrap_or(false);

    (supported && path.is_file()).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_flag_is_not_a_file_argument() {
        assert!(file_argument(std::ffi::OsStr::new("--log"), None).is_none());
    }
}
