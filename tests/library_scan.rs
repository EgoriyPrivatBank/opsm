//! End-to-end scan test: files on disk, scanner thread, database thread.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use opsm::library::{Library, LibraryEvent, TrackFilter};

fn temp_dir(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("opsm-scan-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("create temp dir");
    directory
}

/// 16-bit PCM mono WAV, 0.25 s at 8 kHz.
fn write_wav(path: &Path, frequency: f32) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create parent");
    }

    let rate = 8_000u32;
    let samples = rate / 4;
    let data_size = samples * 2;
    let mut bytes = Vec::new();

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());

    for index in 0..samples {
        let value = (frequency * index as f32 / rate as f32 * std::f32::consts::TAU).sin();
        bytes.extend_from_slice(&((value * 8_000.0) as i16).to_le_bytes());
    }

    let mut file = std::fs::File::create(path).expect("create wav");
    file.write_all(&bytes).expect("write wav");
}

fn wait_finished(events: &Receiver<LibraryEvent>) -> (usize, usize, usize) {
    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            panic!("scan did not finish");
        };

        match events.recv_timeout(left) {
            Ok(LibraryEvent::ScanFinished {
                added,
                removed,
                errors,
            }) => return (added, removed, errors),
            Ok(_) => continue,
            Err(error) => panic!("scan did not finish: {error}"),
        }
    }
}

fn collect_tracks(library: &Library) -> Vec<opsm::library::Track> {
    library.tracks(TrackFilter::default());

    let deadline = Instant::now() + Duration::from_secs(10);

    loop {
        let left = deadline
            .checked_duration_since(Instant::now())
            .expect("no tracks event");

        match library.events().recv_timeout(left) {
            Ok(LibraryEvent::Tracks(tracks)) => return tracks,
            Ok(_) => continue,
            Err(error) => panic!("no tracks event: {error}"),
        }
    }
}

#[test]
fn scans_nested_folders_skips_broken_and_removes_deleted() {
    let directory = temp_dir("basic");
    write_wav(&directory.join("one.wav"), 440.0);
    write_wav(&directory.join("nested").join("two.wav"), 660.0);
    std::fs::write(directory.join("broken.mp3"), b"not audio").expect("write broken");

    let library = Library::open(&directory.join("library.db"), &directory.join("covers"))
        .expect("open library");

    library.scan(vec![directory.clone()]);
    let (added, removed, errors) = wait_finished(library.events());
    assert_eq!(added, 2);
    assert_eq!(removed, 0);
    assert_eq!(errors, 1);

    let tracks = collect_tracks(&library);
    assert_eq!(tracks.len(), 2);
    assert!(tracks.iter().all(|track| track.duration_ms >= 200));

    std::fs::remove_file(directory.join("one.wav")).expect("remove one.wav");
    library.scan(vec![directory.clone()]);
    let (added, removed, _) = wait_finished(library.events());
    assert_eq!(added, 0);
    assert_eq!(removed, 1);

    let tracks = collect_tracks(&library);
    assert_eq!(tracks.len(), 1);

    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn scan_pauses_and_resumes_after_game_mode() {
    let directory = temp_dir("pause");

    for index in 0..40 {
        write_wav(
            &directory.join(format!("track-{index:02}.wav")),
            400.0 + index as f32,
        );
    }

    let library = Library::open(&directory.join("library.db"), &directory.join("covers"))
        .expect("open library");

    library.set_scan_paused(true);
    library.scan(vec![directory.clone()]);

    std::thread::sleep(Duration::from_millis(700));

    let early = library.events().try_recv();
    assert!(
        !matches!(early, Ok(LibraryEvent::ScanFinished { .. })),
        "scan finished while paused"
    );

    library.set_scan_paused(false);
    let (added, removed, errors) = wait_finished(library.events());
    assert_eq!(added, 40);
    assert_eq!(removed, 0);
    assert_eq!(errors, 0);

    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn picks_sidecar_cover_from_track_folder() {
    let directory = temp_dir("cover");
    write_wav(&directory.join("song.wav"), 440.0);
    std::fs::write(directory.join("cover.jpg"), b"fake-jpeg-bytes").expect("write cover");

    let library = Library::open(&directory.join("library.db"), &directory.join("covers"))
        .expect("open library");
    library.scan(vec![directory.clone()]);
    let _ = wait_finished(library.events());

    let tracks = collect_tracks(&library);
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].cover_kind, "folder");
    assert!(tracks[0].cover_ref.is_some());

    let _ = std::fs::remove_dir_all(directory);
}
