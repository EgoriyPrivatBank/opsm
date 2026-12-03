//! Temporary verification program for the audio core (until the UI exists).
//!
//! Run: `cargo run --bin audio_probe -- test-music`

use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use opsm::audio::device;
use opsm::audio::engine::{Command, Engine, Event, PlaybackState};
use opsm::audio::queue::{QueueTrack, Repeat};
use opsm::audio::source::{self, SUPPORTED_EXTENSIONS};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let directory = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("test-music"));

    let tracks = collect(&directory);

    if tracks.is_empty() {
        eprintln!("audio_probe: no supported files in {directory}");
        std::process::exit(1);
    }

    println!("== format check ==");

    for path in &tracks {
        match source::open(path) {
            Ok(decoded) => println!(
                "{:<12} {:>8.2} s  {} Hz  {} ch",
                file_name(path),
                decoded
                    .total_duration()
                    .map(|duration| duration.as_secs_f64())
                    .unwrap_or(-1.0),
                decoded.sample_rate().get(),
                decoded.channels().get()
            ),
            Err(error) => println!("{:<12} ERROR {error}", file_name(path)),
        }
    }

    let mut schedule: Vec<(Duration, Command)> = vec![
        (Duration::from_secs(5), Command::Next),
        (Duration::from_secs(7), Command::Previous),
        (
            Duration::from_secs(9),
            Command::Seek(Duration::from_secs(1)),
        ),
        (Duration::from_secs(10), Command::SetVolume(0.25)),
        (Duration::from_secs(11), Command::Toggle),
        (Duration::from_secs(12), Command::Toggle),
        (Duration::from_secs(13), Command::SetRepeat(Repeat::All)),
        (Duration::from_secs(14), Command::SetMuted(true)),
        (Duration::from_secs(15), Command::SetMuted(false)),
    ];

    if let Ok(devices) = device::list()
        && let Some(other) = devices.iter().find(|output| !output.is_default)
    {
        println!("== switching to device: {} ==", other.name);
        schedule.push((
            Duration::from_secs(16),
            Command::SwitchDevice(other.name.clone()),
        ));
    }

    println!("== playback ==");

    let engine = Engine::spawn();
    engine.send(Command::SetQueue {
        tracks: tracks.iter().cloned().map(QueueTrack::new).collect(),
        start: 0,
    });

    let started = Instant::now();
    let deadline = Duration::from_secs(19);
    let mut next_step = 0;

    loop {
        let elapsed = started.elapsed();

        while next_step < schedule.len() && elapsed >= schedule[next_step].0 {
            engine.send(schedule[next_step].1.clone());
            next_step += 1;
        }

        while let Ok(event) = engine.events().try_recv() {
            print_event(&event);
        }

        if elapsed >= deadline {
            break;
        }

        thread::sleep(Duration::from_millis(50));
    }

    drop(engine);
    println!("== done ==");
}

fn collect(directory: &str) -> Vec<PathBuf> {
    let mut tracks: Vec<PathBuf> = std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| {
                    let extension = extension.to_ascii_lowercase();
                    SUPPORTED_EXTENSIONS.contains(&extension.as_str())
                })
                .unwrap_or(false)
        })
        .collect();

    tracks.sort();
    tracks
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("?")
        .to_owned()
}

fn print_event(event: &Event) {
    match event {
        Event::TrackChanged { path, duration } => println!(
            "track: {} ({:?})",
            file_name(path),
            duration.map(|duration| format!("{:.2} s", duration.as_secs_f64()))
        ),
        Event::Played { path, completed } => println!(
            "played: {} ({})",
            file_name(path),
            if *completed { "finished" } else { "skipped" }
        ),
        Event::ReplayGain { path, gain, peak } => println!(
            "replaygain: {} {gain:+.1} dB peak {peak:.3}",
            file_name(path)
        ),
        Event::State(PlaybackState {
            playing,
            position,
            duration,
            volume,
            muted,
            index,
            queue_len,
            shuffle,
            repeat,
            device,
        }) => println!(
            "state: {} {:.2}/{} vol {:.2} mute {} idx {:?}/{} shuf {} rep {:?} dev {:?}",
            if *playing { "play" } else { "pause" },
            position.as_secs_f32(),
            duration
                .map(|duration| format!("{:.2}", duration.as_secs_f32()))
                .unwrap_or_else(|| String::from("?")),
            volume,
            muted,
            index,
            queue_len,
            shuffle,
            repeat,
            device
        ),
        Event::Error(error) => println!("error: {error}"),
    }
}
