#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;

fn main() -> iced::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // tiny-skia is the intended default, but iced 0.14 on Windows does not
    // present frames after the first one with softbuffer, so the UI freezes.
    // wgpu repaints correctly; switch back when iced fixes softbuffer.
    if env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: no other thread has been spawned yet.
        unsafe { env::set_var("ICED_BACKEND", "wgpu") };
    }

    opsm::app::run()
}
