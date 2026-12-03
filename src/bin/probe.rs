//! Stage-1 probe: window removal with playing audio, tray, OPUS, crossfade math.
//!
//! Run: `cargo run --bin probe -- path\to\file.opus`
//! The window closes itself after 2 s and the probe exits after 6 s, logging
//! whether audio kept playing after the window was destroyed.

#[cfg(not(windows))]
fn main() {
    eprintln!("probe: implemented for Windows only");
}

#[cfg(windows)]
fn main() -> iced::Result {
    use std::env;

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    if env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: no other thread has been spawned yet.
        unsafe { env::set_var("ICED_BACKEND", "tiny-skia") };
    }

    probe::run(env::args().nth(1))
}

#[cfg(windows)]
mod probe {
    use std::path::Path;
    use std::time::{Duration, Instant};

    use iced::widget::{center, container, text};
    use iced::window;
    use iced::{Background, Color, Element, Size, Subscription, Task};
    use opsm::audio::crossfade;
    use opsm::audio::decode::OpusSource;
    use opsm::audio::device;
    use opsm::system::tray::{self, Tray};
    use rodio::source::Source;
    use rodio::{ChannelCount, Sample, SampleRate};

    pub fn run(opus_path: Option<String>) -> iced::Result {
        check_opus(opus_path.as_deref());
        check_crossfade();
        check_devices();

        let result = iced::daemon(boot, update, view)
            .title(|_: &Probe, _: window::Id| String::from("OPSM probe"))
            .theme(|_: &Probe, _: window::Id| iced::Theme::Dark)
            .style(|_: &Probe, _: &iced::Theme| iced::theme::Style {
                background_color: Color::TRANSPARENT,
                text_color: Color::WHITE,
            })
            .subscription(subscription)
            .run();

        log::info!("probe: iced loop returned: {result:?}");
        result
    }

    fn check_opus(path: Option<&str>) {
        let Some(path) = path else {
            log::warn!("probe: no .opus file given, OPUS check skipped");
            return;
        };

        let source = match OpusSource::open(Path::new(path)) {
            Ok(source) => source,
            Err(error) => {
                log::error!("probe: OPUS open failed: {error}");
                return;
            }
        };

        let started = Instant::now();
        let samples = source.count();
        let seconds = samples as f64 / 2.0 / 48_000.0;

        log::info!(
            "probe: OPUS decoded {samples} interleaved samples = {seconds:.2} s in {:?}",
            started.elapsed()
        );
    }

    fn check_crossfade() {
        let configured = Duration::from_secs(30);
        let full = crossfade::fade_duration(
            Duration::from_secs(300),
            Duration::from_secs(300),
            configured,
        );
        let short = crossfade::fade_duration(
            Duration::from_secs(300),
            Duration::from_secs(40),
            configured,
        );

        log::info!("probe: crossfade long tracks = {full:?}, 40 s track = {short:?}");
    }

    fn check_devices() {
        match device::list() {
            Ok(devices) => {
                for output in devices {
                    log::info!(
                        "probe: output device {:?} (default: {})",
                        output.name,
                        output.is_default
                    );
                }
            }
            Err(error) => log::error!("probe: device list failed: {error}"),
        }
    }

    struct Tone {
        phase: f32,
        step: f32,
        channels: ChannelCount,
        sample_rate: SampleRate,
    }

    impl Tone {
        fn new(frequency: f32) -> Self {
            Self {
                phase: 0.0,
                step: std::f32::consts::TAU * frequency / 48_000.0,
                channels: ChannelCount::new(2).expect("stereo"),
                sample_rate: SampleRate::new(48_000).expect("48 kHz"),
            }
        }
    }

    impl Iterator for Tone {
        type Item = Sample;

        fn next(&mut self) -> Option<Self::Item> {
            self.phase = (self.phase + self.step) % std::f32::consts::TAU;
            Some((self.phase.sin() * 0.05) as Sample)
        }
    }

    impl Source for Tone {
        fn current_span_len(&self) -> Option<usize> {
            Some(1_024)
        }

        fn channels(&self) -> ChannelCount {
            self.channels
        }

        fn sample_rate(&self) -> SampleRate {
            self.sample_rate
        }

        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    struct Probe {
        window: Option<window::Id>,
        close_requested: bool,
        sink: Option<rodio::MixerDeviceSink>,
        player: Option<rodio::Player>,
        started: Instant,
        position_at_close: Option<Duration>,
        tray: Option<Tray>,
        exit_mode: String,
    }

    #[derive(Debug, Clone)]
    enum Message {
        Opened(window::Id),
        Closed(window::Id),
        Tick,
    }

    fn boot() -> (Probe, Task<Message>) {
        let (sink, player) = match device::open_default() {
            Ok(sink) => {
                let player = rodio::Player::connect_new(sink.mixer());
                player.append(Tone::new(440.0));
                (Some(sink), Some(player))
            }
            Err(error) => {
                log::error!("probe: no audio output device: {error}");
                (None, None)
            }
        };

        let tray = tray::spawn(opsm::i18n::Lang::Ru);

        let (id, open) = window::open(window::Settings {
            size: Size::new(520.0, 320.0),
            decorations: false,
            transparent: true,
            ..window::Settings::default()
        });

        (
            Probe {
                window: Some(id),
                close_requested: false,
                sink,
                player,
                started: Instant::now(),
                position_at_close: None,
                tray,
                exit_mode: std::env::var("PROBE_MODE").unwrap_or_default(),
            },
            open.map(Message::Opened),
        )
    }

    fn update(probe: &mut Probe, message: Message) -> Task<Message> {
        match message {
            Message::Opened(id) => {
                probe.window = Some(id);
                Task::none()
            }
            Message::Closed(id) => {
                if probe.window == Some(id) {
                    probe.window = None;
                    probe.position_at_close = probe.player.as_ref().map(|player| player.get_pos());
                    log::info!(
                        "probe: window destroyed, audio position = {:?}",
                        probe.position_at_close
                    );
                }

                Task::none()
            }
            Message::Tick => {
                if let Some(tray) = &probe.tray {
                    while let Ok(command) = tray.commands.try_recv() {
                        log::info!("probe: tray command {command:?}");
                    }
                }

                let elapsed = probe.started.elapsed();
                let close_at = if probe.exit_mode == "open" {
                    Duration::from_secs(4)
                } else {
                    Duration::from_secs(2)
                };

                if !probe.close_requested
                    && probe.exit_mode != "open"
                    && probe.exit_mode != "shot"
                    && elapsed >= close_at
                {
                    probe.close_requested = true;

                    if let Some(id) = probe.window {
                        log::info!("probe: closing window while the tone plays");
                        return window::close(id);
                    }
                }

                let exit_at = if probe.exit_mode == "shot" {
                    Duration::from_secs(14)
                } else {
                    Duration::from_secs(6)
                };

                if elapsed >= exit_at {
                    let now = probe.player.as_ref().map(|player| player.get_pos());
                    let advanced = match (probe.position_at_close, now) {
                        (Some(before), Some(now)) => Some(now.saturating_sub(before)),
                        _ => None,
                    };

                    log::info!(
                        "probe: audio advanced after window close = {advanced:?} (now {now:?})"
                    );

                    probe.sink = None;
                    probe.player = None;

                    if probe.exit_mode == "open" {
                        log::info!("probe: exiting while the window is still open");
                        return iced::exit();
                    }

                    log::info!("probe: exiting through an invisible window");
                    return spawn_exit();
                }

                Task::none()
            }
        }
    }

    /// iced 0.14 never wakes a daemon whose last window is gone, so the exit
    /// task only runs when an invisible window is opened in the same batch.
    fn spawn_exit() -> Task<Message> {
        let (_, open) = window::open(window::Settings {
            visible: false,
            ..window::Settings::default()
        });

        Task::batch([open.map(Message::Opened), iced::exit()])
    }

    fn view(_probe: &Probe, _window: window::Id) -> Element<'_, Message> {
        center(
            container(text("OPSM probe: this window closes in 2 s").size(20))
                .padding(24)
                .style(|_theme| container::Style {
                    background: Some(Background::Color(Color::from_rgba(0.58, 0.33, 0.96, 0.5))),
                    ..container::Style::default()
                }),
        )
        .into()
    }

    fn subscription(_probe: &Probe) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick),
            window::close_events().map(Message::Closed),
        ])
    }
}
