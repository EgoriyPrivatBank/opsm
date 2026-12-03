//! Temporary verification program for the library (until the UI exists).
//!
//! Run: `cargo run --bin library_probe -- test-music`

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use opsm::library::{Library, LibraryEvent, SortKey, TrackFilter};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let directory = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("test-music"));
    let data = std::env::temp_dir().join(format!("opsm-library-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);

    let library =
        Library::open(&data.join("library.db"), &data.join("covers")).expect("library opens");

    let started = Instant::now();
    library.scan(vec![PathBuf::from(&directory)]);

    let (added, removed, errors) = wait_scan(library.events());
    println!(
        "scan: +{added} -{removed} errors {errors} in {:.2} s",
        started.elapsed().as_secs_f32()
    );

    library.tracks(TrackFilter {
        sort: SortKey::Title,
        ..TrackFilter::default()
    });

    let tracks = wait_tracks(library.events());
    println!("tracks: {}", tracks.len());

    for track in tracks.iter().take(5) {
        println!(
            "  {:<40} {:<20} {:<20} {:>5.1} s  cover={}",
            track.title,
            track.artist,
            track.album,
            track.duration_ms as f32 / 1000.0,
            track.cover_kind
        );
    }

    library.albums();
    let albums = wait_albums(library.events());
    println!("albums: {}", albums.len());

    library.artists();
    let artists = wait_artists(library.events());
    println!("artists: {}", artists.len());

    library.genres();
    let genres = wait_genres(library.events());
    println!("genres: {}", genres.len());

    library.duplicates();
    let duplicates = wait_duplicates(library.events());
    println!("duplicate groups: {}", duplicates.len());

    library.tracks(TrackFilter {
        search: String::from("tone"),
        ..TrackFilter::default()
    });
    let found = wait_tracks(library.events());
    println!("search \"tone\": {}", found.len());
}

fn wait_scan(events: &Receiver<LibraryEvent>) -> (usize, usize, usize) {
    let deadline = Instant::now() + Duration::from_secs(600);
    let mut last_report = 0;

    loop {
        let left = deadline
            .checked_duration_since(Instant::now())
            .expect("scan timeout");

        match events.recv_timeout(left) {
            Ok(LibraryEvent::ScanProgress { done, total, .. }) => {
                if done >= last_report + 200 {
                    last_report = done;
                    println!("  progress {done}/{total}");
                }
            }
            Ok(LibraryEvent::ScanFinished {
                added,
                removed,
                errors,
            }) => return (added, removed, errors),
            Ok(LibraryEvent::Error(error)) => eprintln!("error: {error}"),
            Ok(_) => continue,
            Err(error) => panic!("scan did not finish: {error}"),
        }
    }
}

fn wait_for<T>(
    events: &Receiver<LibraryEvent>,
    extract: impl Fn(LibraryEvent) -> Result<T, LibraryEvent>,
) -> T {
    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        let left = deadline
            .checked_duration_since(Instant::now())
            .expect("event timeout");

        match events.recv_timeout(left) {
            Ok(event) => match extract(event) {
                Ok(value) => return value,
                Err(again) => {
                    if let LibraryEvent::Error(error) = again {
                        eprintln!("error: {error}");
                    }
                }
            },
            Err(error) => panic!("event did not arrive: {error}"),
        }
    }
}

fn wait_tracks(events: &Receiver<LibraryEvent>) -> Vec<opsm::library::Track> {
    wait_for(events, |event| match event {
        LibraryEvent::Tracks(tracks) => Ok(tracks),
        other => Err(other),
    })
}

fn wait_albums(events: &Receiver<LibraryEvent>) -> Vec<opsm::library::GroupSummary> {
    wait_for(events, |event| match event {
        LibraryEvent::Albums(albums) => Ok(albums),
        other => Err(other),
    })
}

fn wait_artists(events: &Receiver<LibraryEvent>) -> Vec<opsm::library::GroupSummary> {
    wait_for(events, |event| match event {
        LibraryEvent::Artists(artists) => Ok(artists),
        other => Err(other),
    })
}

fn wait_genres(events: &Receiver<LibraryEvent>) -> Vec<opsm::library::GroupSummary> {
    wait_for(events, |event| match event {
        LibraryEvent::Genres(genres) => Ok(genres),
        other => Err(other),
    })
}

fn wait_duplicates(events: &Receiver<LibraryEvent>) -> Vec<opsm::library::DuplicateGroup> {
    wait_for(events, |event| match event {
        LibraryEvent::Duplicates(groups) => Ok(groups),
        other => Err(other),
    })
}
