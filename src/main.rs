use std::env;

fn main() -> iced::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // Default to the software renderer so the player does not compete for the GPU.
    // ICED_BACKEND must be read before iced starts, hence setting it before `run`.
    if env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: no other thread has been spawned yet.
        unsafe { env::set_var("ICED_BACKEND", "tiny-skia") };
    }

    opsm::app::run()
}
