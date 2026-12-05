//! Music library: SQLite storage, folder scanning, tags and covers.

pub mod covers;
pub mod db;
pub mod scan;
pub mod tags;

use std::path::PathBuf;
use std::thread::JoinHandle;

use crossbeam_channel::{Receiver, Sender};

/// A library track as stored in the database and shown in lists.
#[derive(Debug, Clone, PartialEq)]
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
    pub weight: f64,
    pub favorite: bool,
    pub disliked: bool,
    pub lyrics_path: Option<String>,
    pub replay_gain: Option<f32>,
    pub replay_peak: Option<f32>,
    pub replay_checked: bool,
    /// Set for a playlist entry whose file is no longer in the library.
    pub missing: bool,
}

/// A playlist row shown in the sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistSummary {
    pub id: i64,
    pub name: String,
    pub tracks: usize,
    /// The user's own cover for this playlist, if one was chosen.
    pub icon_path: Option<String>,
    /// Up to four track covers used for the automatic mosaic.
    pub covers: Vec<String>,
}

/// What happened to the track that just left playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayEvent {
    Skip,
    Finish,
}

/// Everything the scanner knows about a file before it reaches the database.
#[derive(Debug, Clone, PartialEq)]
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
    pub replay_gain: Option<f32>,
    pub replay_peak: Option<f32>,
    pub replay_checked: bool,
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
    /// Rows for dropped or forwarded paths, independent of any active search.
    ResolvedPaths(Vec<(String, Option<Track>)>),
    /// Results of a limited search for the search panel.
    SearchResults {
        generation: u64,
        rows: Vec<Track>,
    },
    Favorites(Vec<Track>),
    TrackUpdated(Box<Track>),
    Playlists(Vec<PlaylistSummary>),
    PlaylistCreated(i64),
    PlaylistTracks {
        id: i64,
        tracks: Vec<Track>,
    },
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
    ResolvePaths(Vec<String>),
    Search {
        query: String,
        limit: usize,
        generation: u64,
    },
    DeleteTrack(String),
    Favorites,
    Playlists,
    PlaylistTracks(i64),
    CreatePlaylist(String),
    RenamePlaylist {
        id: i64,
        name: String,
    },
    DeletePlaylist(i64),
    SetPlaylistOrder(Vec<i64>),
    SetPlaylistIcon {
        id: i64,
        path: Option<String>,
    },
    AddToPlaylist {
        playlist_id: i64,
        path: String,
    },
    RemoveFromPlaylist {
        playlist_id: i64,
        path: String,
    },
    SetFavorite {
        path: String,
        favorite: bool,
    },
    SetDisliked {
        path: String,
        disliked: bool,
    },
    ApplyPlayEvent {
        path: String,
        event: PlayEvent,
    },
    SetLyricsPath {
        path: String,
        lyrics_path: Option<String>,
    },
    SetReplayGain {
        path: String,
        gain: f32,
        peak: f32,
    },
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
    scan_pause: std::sync::Arc<std::sync::atomic::AtomicBool>,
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
            scan_pause: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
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
            self.scan_pause.clone(),
        );
    }

    /// Game mode holds the scan between files and resumes it afterwards.
    pub fn set_scan_paused(&self, paused: bool) {
        self.scan_pause
            .store(paused, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn cancel_scan(&self) {
        self.scan_cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn tracks(&self, filter: TrackFilter) {
        let _ = self.commands.send(DbCommand::Tracks(filter));
    }

    pub fn resolve_paths(&self, paths: Vec<String>) {
        let _ = self.commands.send(DbCommand::ResolvePaths(paths));
    }

    /// Runs a limited search for the search panel.
    pub fn search(&self, query: String, limit: usize, generation: u64) {
        let _ = self.commands.send(DbCommand::Search {
            query,
            limit,
            generation,
        });
    }

    /// Removes a track row and its playlist links; the file is not touched.
    pub fn delete_track(&self, path: String) {
        let _ = self.commands.send(DbCommand::DeleteTrack(path));
    }

    pub fn favorites(&self) {
        let _ = self.commands.send(DbCommand::Favorites);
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

    pub fn playlists(&self) {
        let _ = self.commands.send(DbCommand::Playlists);
    }

    pub fn playlist_tracks(&self, id: i64) {
        let _ = self.commands.send(DbCommand::PlaylistTracks(id));
    }

    pub fn create_playlist(&self, name: String) {
        let _ = self.commands.send(DbCommand::CreatePlaylist(name));
    }

    pub fn rename_playlist(&self, id: i64, name: String) {
        let _ = self.commands.send(DbCommand::RenamePlaylist { id, name });
    }

    pub fn delete_playlist(&self, id: i64) {
        let _ = self.commands.send(DbCommand::DeletePlaylist(id));
    }

    pub fn set_playlist_order(&self, ids: Vec<i64>) {
        let _ = self.commands.send(DbCommand::SetPlaylistOrder(ids));
    }

    pub fn set_playlist_icon(&self, id: i64, path: Option<String>) {
        let _ = self.commands.send(DbCommand::SetPlaylistIcon { id, path });
    }

    pub fn add_to_playlist(&self, playlist_id: i64, path: String) {
        let _ = self
            .commands
            .send(DbCommand::AddToPlaylist { playlist_id, path });
    }

    pub fn remove_from_playlist(&self, playlist_id: i64, path: String) {
        let _ = self
            .commands
            .send(DbCommand::RemoveFromPlaylist { playlist_id, path });
    }

    pub fn set_favorite(&self, path: String, favorite: bool) {
        let _ = self
            .commands
            .send(DbCommand::SetFavorite { path, favorite });
    }

    pub fn set_disliked(&self, path: String, disliked: bool) {
        let _ = self
            .commands
            .send(DbCommand::SetDisliked { path, disliked });
    }

    pub fn apply_play_event(&self, path: String, event: PlayEvent) {
        let _ = self
            .commands
            .send(DbCommand::ApplyPlayEvent { path, event });
    }

    pub fn set_lyrics_path(&self, path: String, lyrics_path: Option<String>) {
        let _ = self
            .commands
            .send(DbCommand::SetLyricsPath { path, lyrics_path });
    }

    pub fn set_replay_gain(&self, path: String, gain: f32, peak: f32) {
        let _ = self
            .commands
            .send(DbCommand::SetReplayGain { path, gain, peak });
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
