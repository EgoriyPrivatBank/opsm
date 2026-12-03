//! Scans folders and feeds parsed tracks to the database thread.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use crossbeam_channel::Sender;

use crate::audio::source::SUPPORTED_EXTENSIONS;
use crate::library::covers::CoverStore;
use crate::library::tags;
use crate::library::{DbCommand, TrackInput};

const BATCH_SIZE: usize = 32;

pub fn spawn(
    roots: Vec<PathBuf>,
    commands: Sender<DbCommand>,
    covers: &Path,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
) {
    let covers = covers.to_path_buf();

    let _ = thread::Builder::new()
        .name(String::from("opsm-scan"))
        .spawn(move || scan(roots, commands, covers, cancel, pause));
}

fn scan(
    roots: Vec<PathBuf>,
    commands: Sender<DbCommand>,
    covers_dir: PathBuf,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
) {
    let covers = CoverStore::new(&covers_dir);
    let mut files = Vec::new();

    for root in &roots {
        walk(root, &mut files);
    }

    files.sort();
    files.dedup();
    let total = files.len();

    if commands
        .send(DbCommand::BeginScan {
            roots: roots.clone(),
            total,
        })
        .is_err()
    {
        return;
    }

    let mut batch = Vec::with_capacity(BATCH_SIZE);
    let mut errors = 0;
    let mut failed = Vec::new();

    for path in files {
        if cancel.load(Ordering::Relaxed) {
            break;
        }

        // Game mode holds the scan between files; it resumes where it stopped.
        while pause.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
        }

        if cancel.load(Ordering::Relaxed) {
            break;
        }

        // A crafted file must not take the whole scanner thread down.
        let parsed = catch_unwind(AssertUnwindSafe(|| tags::read(&path, &covers)));

        match parsed {
            Ok(Ok(info)) => {
                let (mtime, size) = metadata(&path);
                batch.push(TrackInput {
                    path: path.to_string_lossy().into_owned(),
                    title: info.title,
                    artist: info.artist,
                    album: info.album,
                    genre: info.genre,
                    year: info.year,
                    duration_ms: info.duration_ms,
                    mtime,
                    size,
                    cover_kind: info.cover_kind,
                    cover_ref: info.cover_ref,
                    replay_gain: info.replay_gain,
                    replay_peak: info.replay_peak,
                    replay_checked: info.replay_gain.is_some(),
                });

                if batch.len() >= BATCH_SIZE {
                    send_batch(&commands, &mut batch, errors);
                }
            }
            Ok(Err(error)) => {
                errors += 1;
                failed.push(path.to_string_lossy().into_owned());
                log::warn!("scan: {}: {error}", path.display());
            }
            Err(_) => {
                errors += 1;
                failed.push(path.to_string_lossy().into_owned());
                log::warn!("scan: {}: parser panicked", path.display());
            }
        }
    }

    send_batch(&commands, &mut batch, errors);
    let _ = commands.send(DbCommand::FinishScan { errors, failed });
}

fn send_batch(commands: &Sender<DbCommand>, batch: &mut Vec<TrackInput>, errors: usize) {
    if batch.is_empty() {
        return;
    }

    let _ = commands.send(DbCommand::Batch {
        inputs: std::mem::take(batch),
        errors,
    });
}

fn walk(directory: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();

        if file_type.is_dir() {
            walk(&path, files);
        } else if file_type.is_file() && supported(&path) {
            files.push(path);
        }
    }
}

fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            let extension = extension.to_ascii_lowercase();
            SUPPORTED_EXTENSIONS.contains(&extension.as_str())
        })
        .unwrap_or(false)
}

fn metadata(path: &Path) -> (i64, u64) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return (0, 0);
    };

    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or_default();

    (modified, metadata.len())
}
