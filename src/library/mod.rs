//! Music library: SQLite storage, folder scanning, tags and covers.

pub mod covers;
pub mod db;
pub mod scan;
pub mod tags;

use std::path::PathBuf;
use std::thread::JoinHandle;

use crossbeam_channel::{Receiver, Sender};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: Option<u16>,
    pub duration_ms: u64,
    pub added_at: i64,
    pub cover_kind: String,
    pub cover_ref: Option<String>,
}

/// Everything the scanner knows about a file before it reaches the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackInput {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: Option<u16>,
    pub duration_ms: u64,
    pub mtime: i64,
    pub size: u64,
    pub cover_kind: String,
    pub cover_ref: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Title,
    Artist,
    Album,
    Genre,
    Year,
    Duration,
    AddedAt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackFilter {
    pub search: String,
    pub sort: SortKey,
    pub descending: bool,
}

impl Default for TrackFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            sort: SortKey::Artist,
            descending: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSummary {
    pub name: String,
    pub artist: String,
    pub tracks: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub title: String,
    pub artist: String,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum LibraryEvent {
    ScanProgress {
        done: usize,
        total: usize,
        errors: usize,
    },
    ScanFinished {
        added: usize,
        removed: usize,
        errors: usize,
    },
    Tracks(Vec<Track>),
    Albums(Vec<GroupSummary>),
    Artists(Vec<GroupSummary>),
    Genres(Vec<GroupSummary>),
    Duplicates(Vec<DuplicateGroup>),
    Error(String),
}

#[derive(Debug, Clone)]
pub enum DbCommand {
    BeginScan {
        roots: Vec<PathBuf>,
        total: usize,
    },
    Batch {
        inputs: Vec<TrackInput>,
        errors: usize,
    },
    FinishScan {
        errors: usize,
        failed: Vec<String>,
    },
    Tracks(TrackFilter),
    Albums,
    Artists,
    Genres,
    Duplicates,
    Shutdown,
}

/// Public facade: commands go to the database thread, results come back as events.
pub struct Library {
    commands: Sender<DbCommand>,
    events: Receiver<LibraryEvent>,
    covers: covers::CoverStore,
    scan_cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Library {
    pub fn open(database: &std::path::Path, covers_dir: &std::path::Path) -> Result<Self, String> {
        let (commands, command_receiver) = crossbeam_channel::unbounded();
        let (event_sender, events) = crossbeam_channel::unbounded();
        let (ready_sender, ready_receiver) = std::sync::mpsc::channel();

        let database = database.to_path_buf();
        let thread = std::thread::Builder::new()
            .name(String::from("opsm-library"))
            .spawn(move || db::run(&database, command_receiver, event_sender, ready_sender))
            .map_err(|error| error.to_string())?;

        match ready_receiver.recv() {
            Ok(Ok(())) => {}
            Ok(Err(error)) => return Err(error),
            Err(error) => return Err(error.to_string()),
        }

        Ok(Self {
            commands,
            events,
            covers: covers::CoverStore::new(covers_dir),
            scan_cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            thread: Some(thread),
        })
    }

    pub fn scan(&self, roots: Vec<PathBuf>) {
        self.scan_cancel
            .store(false, std::sync::atomic::Ordering::Relaxed);

        scan::spawn(
            roots,
            self.commands.clone(),
            self.covers.path(),
            self.scan_cancel.clone(),
        );
    }

    pub fn cancel_scan(&self) {
        self.scan_cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn tracks(&self, filter: TrackFilter) {
        let _ = self.commands.send(DbCommand::Tracks(filter));
    }

    pub fn albums(&self) {
        let _ = self.commands.send(DbCommand::Albums);
    }

    pub fn artists(&self) {
        let _ = self.commands.send(DbCommand::Artists);
    }

    pub fn genres(&self) {
        let _ = self.commands.send(DbCommand::Genres);
    }

    pub fn duplicates(&self) {
        let _ = self.commands.send(DbCommand::Duplicates);
    }

    pub fn events(&self) -> &Receiver<LibraryEvent> {
        &self.events
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        self.scan_cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = self.commands.send(DbCommand::Shutdown);

        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
