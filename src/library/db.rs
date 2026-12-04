//! SQLite storage for tracks and folders.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crossbeam_channel::{Receiver, Sender};
use rusqlite::{Connection, params};

use crate::library::{
    DbCommand, DuplicateGroup, GroupSummary, LibraryEvent, PlayEvent, PlaylistSummary, SortKey,
    Track, TrackFilter, TrackInput,
};
use crate::smart::weights;

const TRACK_COLUMNS: &str = "id, path, title, artist, album, genre, year, duration_ms, added_at,
     cover_kind, cover_ref, weight, weight_changed_at, favorite, disliked, lyrics_path,
     replay_gain, replay_peak, replay_checked, missing";

pub struct Db {
    connection: Connection,
    before_count: usize,
    roots: Vec<String>,
    scanning: bool,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let connection = Connection::open(path).map_err(|error| error.to_string())?;
        Self::prepare(connection)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let connection = Connection::open_in_memory().map_err(|error| error.to_string())?;
        Self::prepare(connection)
    }

    fn prepare(connection: Connection) -> Result<Self, String> {
        connection
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
            .map_err(|error| error.to_string())?;

        let db = Self {
            connection,
            before_count: 0,
            roots: Vec::new(),
            scanning: false,
        };
        db.create_schema()?;
        db.migrate()?;

        Ok(db)
    }

    fn create_schema(&self) -> Result<(), String> {
        self.connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS tracks (
                    id INTEGER PRIMARY KEY,
                    path TEXT NOT NULL UNIQUE,
                    title TEXT NOT NULL,
                    artist TEXT NOT NULL,
                    album TEXT NOT NULL,
                    genre TEXT NOT NULL,
                    year INTEGER,
                    duration_ms INTEGER NOT NULL,
                    added_at INTEGER NOT NULL,
                    mtime INTEGER NOT NULL,
                    size INTEGER NOT NULL,
                    search_key TEXT NOT NULL,
                    cover_kind TEXT NOT NULL,
                    cover_ref TEXT,
                    weight REAL NOT NULL DEFAULT 1.0,
                    weight_changed_at INTEGER NOT NULL DEFAULT 0,
                    favorite INTEGER NOT NULL DEFAULT 0,
                    disliked INTEGER NOT NULL DEFAULT 0,
                    lyrics_path TEXT,
                    replay_gain REAL,
                    replay_peak REAL,
                    replay_checked INTEGER NOT NULL DEFAULT 0,
                    missing INTEGER NOT NULL DEFAULT 0
                 );
                 CREATE INDEX IF NOT EXISTS tracks_artist ON tracks(artist);
                 CREATE INDEX IF NOT EXISTS tracks_album ON tracks(album);
                 CREATE TABLE IF NOT EXISTS folders (
                    id INTEGER PRIMARY KEY,
                    path TEXT NOT NULL UNIQUE,
                    added_at INTEGER NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS playlists (
                    id INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    position INTEGER NOT NULL DEFAULT 0,
                    icon_path TEXT
                 );
                 CREATE TABLE IF NOT EXISTS playlist_items (
                    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
                    path TEXT NOT NULL,
                    position INTEGER NOT NULL,
                    PRIMARY KEY (playlist_id, path)
                 );
                 CREATE TEMP TABLE IF NOT EXISTS scan_seen (path TEXT PRIMARY KEY);",
            )
            .map_err(|error| error.to_string())
    }

    /// Adds columns introduced after the first release to old databases.
    fn migrate(&self) -> Result<(), String> {
        let tracks = [
            ("weight", "REAL NOT NULL DEFAULT 1.0"),
            ("weight_changed_at", "INTEGER NOT NULL DEFAULT 0"),
            ("favorite", "INTEGER NOT NULL DEFAULT 0"),
            ("disliked", "INTEGER NOT NULL DEFAULT 0"),
            ("lyrics_path", "TEXT"),
            ("replay_gain", "REAL"),
            ("replay_peak", "REAL"),
            ("replay_checked", "INTEGER NOT NULL DEFAULT 0"),
            ("missing", "INTEGER NOT NULL DEFAULT 0"),
        ];
        let playlists = [
            ("position", "INTEGER NOT NULL DEFAULT 0"),
            ("icon_path", "TEXT"),
        ];

        let transaction = self
            .connection
            .unchecked_transaction()
            .map_err(|error| error.to_string())?;

        for (table, columns) in [("tracks", &tracks[..]), ("playlists", &playlists[..])] {
            let existing = Self::table_columns(&transaction, table)?;
            for (name, kind) in columns {
                if !existing.contains(*name) {
                    transaction
                        .execute(&format!("ALTER TABLE {table} ADD COLUMN {name} {kind}"), [])
                        .map_err(|error| error.to_string())?;
                }
            }
        }

        transaction.commit().map_err(|error| error.to_string())
    }

    fn table_columns(connection: &Connection, table: &str) -> Result<HashSet<String>, String> {
        let mut statement = connection
            .prepare(&format!("PRAGMA table_info({table})"))
            .map_err(|error| error.to_string())?;
        statement
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|error| error.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|error| error.to_string())
    }

    pub fn begin_scan(&mut self, roots: &[PathBuf], total: usize) -> Result<(), String> {
        if self.scanning {
            return Err(String::from("scan already running"));
        }

        self.scanning = true;
        self.before_count = self.count()?;
        self.roots = roots
            .iter()
            .map(|root| root.to_string_lossy().into_owned())
            .collect();

        self.connection
            .execute("DELETE FROM scan_seen", [])
            .map_err(|error| error.to_string())?;

        for root in roots {
            self.connection
                .execute(
                    "INSERT OR IGNORE INTO folders (path, added_at) VALUES (?1, ?2)",
                    params![root.to_string_lossy(), now()],
                )
                .map_err(|error| error.to_string())?;
        }

        let _ = total;

        Ok(())
    }

    /// Upserts one batch atomically and remembers every path it touched.
    pub fn apply_batch(&mut self, inputs: &[TrackInput]) -> Result<(), String> {
        let paths: Vec<String> = inputs.iter().map(|input| input.path.clone()).collect();
        let transaction = self
            .connection
            .transaction()
            .map_err(|error| error.to_string())?;

        for input in inputs {
            transaction
                .execute(
                    "INSERT INTO tracks
                        (path, title, artist, album, genre, year, duration_ms, added_at,
                         mtime, size, search_key, cover_kind, cover_ref, replay_gain, replay_peak,
                        replay_checked)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
                     ON CONFLICT(path) DO UPDATE SET
                        title = excluded.title,
                        artist = excluded.artist,
                        album = excluded.album,
                        genre = excluded.genre,
                        year = excluded.year,
                        duration_ms = excluded.duration_ms,
                        mtime = excluded.mtime,
                        size = excluded.size,
                        search_key = excluded.search_key,
                        cover_kind = excluded.cover_kind,
                        cover_ref = excluded.cover_ref,
                        replay_gain = excluded.replay_gain,
                        replay_peak = excluded.replay_peak,
                        replay_checked = excluded.replay_checked,
                        missing = 0",
                    params![
                        input.path,
                        input.title,
                        input.artist,
                        input.album,
                        input.genre,
                        input.year.map(i64::from),
                        input.duration_ms as i64,
                        now(),
                        input.mtime,
                        input.size as i64,
                        search_key(&input.title, &input.artist, &input.album, &input.genre),
                        input.cover_kind,
                        input.cover_ref,
                        input.replay_gain,
                        input.replay_peak,
                        i64::from(input.replay_checked),
                    ],
                )
                .map_err(|error| error.to_string())?;
        }

        for path in &paths {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO scan_seen (path) VALUES (?1)",
                    params![path],
                )
                .map_err(|error| error.to_string())?;
        }

        transaction.commit().map_err(|error| error.to_string())
    }

    pub fn finish_scan(&mut self, keep: &[String]) -> Result<(usize, usize), String> {
        self.scanning = false;

        for path in keep {
            self.connection
                .execute(
                    "INSERT OR IGNORE INTO scan_seen (path) VALUES (?1)",
                    params![path],
                )
                .map_err(|error| error.to_string())?;
        }

        let mut condition = String::new();
        let mut arguments = Vec::new();

        for (index, root) in self.roots.iter().enumerate() {
            if index > 0 {
                condition.push_str(" OR ");
            }

            condition.push_str(&format!("path LIKE ?{} ESCAPE '\\'", index + 1));
            arguments.push(root_pattern(root));
        }

        if condition.is_empty() {
            condition.push_str("1 = 0");
        }

        let sql = format!(
            "UPDATE tracks SET missing = 1
             WHERE path NOT IN (SELECT path FROM scan_seen)
               AND missing = 0
               AND ({condition})"
        );

        let removed = self
            .connection
            .execute(&sql, rusqlite::params_from_iter(arguments.iter()))
            .map_err(|error| error.to_string())?;

        let after = self.count()?;
        let added = (after + removed).saturating_sub(self.before_count);

        Ok((added, removed))
    }

    pub fn tracks(&self, filter: &TrackFilter) -> Result<Vec<Track>, String> {
        let order = match filter.sort {
            SortKey::Title => "title",
            SortKey::Artist => "artist",
            SortKey::Album => "album",
            SortKey::Genre => "genre",
            SortKey::Year => "year",
            SortKey::Duration => "duration_ms",
            SortKey::AddedAt => "added_at",
        };
        let direction = if filter.descending { "DESC" } else { "ASC" };

        let sql = format!(
            "SELECT {TRACK_COLUMNS}
             FROM tracks
             WHERE missing = 0 AND search_key LIKE ?1 ESCAPE '\\'
             ORDER BY {order} {direction}, title COLLATE NOCASE"
        );

        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| error.to_string())?;

        let pattern = format!("%{}%", escape_like(&filter.search.to_lowercase()));
        let rows = statement
            .query_map(params![pattern], track_from_row)
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    pub fn favorites(&self) -> Result<Vec<Track>, String> {
        let mut statement = self
            .connection
            .prepare(&format!(
                "SELECT {TRACK_COLUMNS} FROM tracks WHERE favorite = 1
                 ORDER BY title COLLATE NOCASE"
            ))
            .map_err(|error| error.to_string())?;

        let rows = statement
            .query_map([], track_from_row)
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    /// Deletes the track row and its playlist links; the file stays on disk.
    pub fn delete_track(&mut self, path: &str) -> Result<(), String> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|error| error.to_string())?;

        transaction
            .execute("DELETE FROM playlist_items WHERE path = ?1", params![path])
            .map_err(|error| error.to_string())?;
        transaction
            .execute("DELETE FROM tracks WHERE path = ?1", params![path])
            .map_err(|error| error.to_string())?;
        transaction.commit().map_err(|error| error.to_string())
    }

    /// Returns at most `limit` tracks matching `query`, ignoring missing rows.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Track>, String> {
        let query = query.trim();

        if query.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }

        let mut statement = self
            .connection
            .prepare(&format!(
                "SELECT {TRACK_COLUMNS}
                 FROM tracks
                 WHERE missing = 0 AND search_key LIKE ?1 ESCAPE '\\'
                 ORDER BY title COLLATE NOCASE
                 LIMIT ?2"
            ))
            .map_err(|error| error.to_string())?;

        let pattern = format!("%{}%", escape_like(&query.to_lowercase()));
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = statement
            .query_map(params![pattern, limit], track_from_row)
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    fn track_by_path(&self, path: &str) -> Result<Track, String> {
        self.connection
            .query_row(
                &format!("SELECT {TRACK_COLUMNS} FROM tracks WHERE path = ?1"),
                params![path],
                track_from_row,
            )
            .map_err(|error| error.to_string())
    }

    /// Resolves paths against every stored row, regardless of the visible search.
    pub fn resolve_paths(&self, paths: &[String]) -> Vec<(String, Option<Track>)> {
        paths
            .iter()
            .map(|path| (path.clone(), self.track_by_path(path).ok()))
            .collect()
    }

    pub fn playlists(&self) -> Result<Vec<PlaylistSummary>, String> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT p.id, p.name, COUNT(i.path), p.icon_path
                 FROM playlists p LEFT JOIN playlist_items i ON i.playlist_id = p.id
                 GROUP BY p.id ORDER BY p.position, p.name COLLATE NOCASE",
            )
            .map_err(|error| error.to_string())?;

        let mut playlists: Vec<PlaylistSummary> = statement
            .query_map([], |row| {
                Ok(PlaylistSummary {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    tracks: row.get::<_, i64>(2)? as usize,
                    icon_path: row.get(3)?,
                    covers: Vec::new(),
                })
            })
            .map_err(|error| error.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|error| error.to_string())?;

        drop(statement);

        let mut covers = self
            .connection
            .prepare(
                "SELECT t.cover_ref FROM playlist_items i
                 JOIN tracks t ON t.path = i.path
                 WHERE i.playlist_id = ?1 AND t.cover_ref IS NOT NULL AND t.cover_ref <> ''
                 ORDER BY i.position LIMIT 4",
            )
            .map_err(|error| error.to_string())?;

        for playlist in &mut playlists {
            playlist.covers = covers
                .query_map(params![playlist.id], |row| row.get::<_, String>(0))
                .map_err(|error| error.to_string())?
                .collect::<Result<_, _>>()
                .map_err(|error| error.to_string())?;
        }

        Ok(playlists)
    }

    pub fn create_playlist(&mut self, name: &str) -> Result<i64, String> {
        let name = checked_name(name)?;
        let position: i64 = self
            .connection
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM playlists",
                [],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;

        self.connection
            .execute(
                "INSERT INTO playlists (name, created_at, position) VALUES (?1, ?2, ?3)",
                params![name, now(), position],
            )
            .map_err(|error| error.to_string())?;

        Ok(self.connection.last_insert_rowid())
    }

    /// Stores the sidebar order; the list is expected to contain every playlist.
    pub fn set_playlist_order(&mut self, ids: &[i64]) -> Result<(), String> {
        let transaction = self
            .connection
            .unchecked_transaction()
            .map_err(|error| error.to_string())?;

        for (position, id) in ids.iter().enumerate() {
            transaction
                .execute(
                    "UPDATE playlists SET position = ?1 WHERE id = ?2",
                    params![position as i64, id],
                )
                .map_err(|error| error.to_string())?;
        }

        transaction.commit().map_err(|error| error.to_string())
    }

    pub fn set_playlist_icon(&mut self, id: i64, icon: Option<&str>) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE playlists SET icon_path = ?1 WHERE id = ?2",
                params![icon, id],
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    }

    pub fn rename_playlist(&mut self, id: i64, name: &str) -> Result<(), String> {
        let name = checked_name(name)?;
        self.connection
            .execute(
                "UPDATE playlists SET name = ?1 WHERE id = ?2",
                params![name, id],
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    }

    pub fn delete_playlist(&mut self, id: i64) -> Result<(), String> {
        self.connection
            .execute("DELETE FROM playlists WHERE id = ?1", params![id])
            .map_err(|error| error.to_string())?;

        Ok(())
    }

    pub fn add_to_playlist(&mut self, playlist_id: i64, path: &str) -> Result<(), String> {
        let position: i64 = self
            .connection
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_items WHERE playlist_id = ?1",
                params![playlist_id],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;

        self.connection
            .execute(
                "INSERT OR IGNORE INTO playlist_items (playlist_id, path, position)
                 VALUES (?1, ?2, ?3)",
                params![playlist_id, path, position],
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    }

    pub fn remove_from_playlist(&mut self, playlist_id: i64, path: &str) -> Result<(), String> {
        self.connection
            .execute(
                "DELETE FROM playlist_items WHERE playlist_id = ?1 AND path = ?2",
                params![playlist_id, path],
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    }

    pub fn playlist_tracks(&self, playlist_id: i64) -> Result<Vec<Track>, String> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT t.id, i.path,
                        COALESCE(t.title, ''), COALESCE(t.artist, ''), COALESCE(t.album, ''),
                        COALESCE(t.genre, ''), t.year, COALESCE(t.duration_ms, 0),
                        COALESCE(t.added_at, 0), COALESCE(t.cover_kind, 'none'), t.cover_ref,
                        COALESCE(t.weight, 1.0), COALESCE(t.weight_changed_at, 0),
                        COALESCE(t.favorite, 0), COALESCE(t.disliked, 0), t.lyrics_path,
                        t.replay_gain, t.replay_peak, COALESCE(t.replay_checked, 0),
                        t.id IS NULL OR COALESCE(t.missing, 0) = 1
                 FROM playlist_items i
                 LEFT JOIN tracks t ON t.path = i.path
                 WHERE i.playlist_id = ?1
                 ORDER BY i.position",
            )
            .map_err(|error| error.to_string())?;

        let rows = statement
            .query_map(params![playlist_id], |row| {
                Ok(Track {
                    id: row.get::<_, Option<i64>>(0)?.unwrap_or_default(),
                    path: row.get(1)?,
                    title: row.get(2)?,
                    artist: row.get(3)?,
                    album: row.get(4)?,
                    genre: row.get(5)?,
                    year: row.get::<_, Option<i64>>(6)?.map(|year| year as u16),
                    duration_ms: row.get::<_, i64>(7)? as u64,
                    added_at: row.get(8)?,
                    cover_kind: row.get(9)?,
                    cover_ref: row.get(10)?,
                    weight: restored_weight(row.get(11)?, row.get(12)?),
                    favorite: row.get::<_, i64>(13)? != 0,
                    disliked: row.get::<_, i64>(14)? != 0,
                    lyrics_path: row.get(15)?,
                    replay_gain: row.get(16)?,
                    replay_peak: row.get(17)?,
                    replay_checked: row.get::<_, i64>(18)? != 0,
                    missing: row.get::<_, i64>(19)? != 0,
                })
            })
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    pub fn set_favorite(&mut self, path: &str, favorite: bool) -> Result<Track, String> {
        self.connection
            .execute(
                "UPDATE tracks SET favorite = ?1 WHERE path = ?2",
                params![i64::from(favorite), path],
            )
            .map_err(|error| error.to_string())?;

        self.track_by_path(path)
    }

    pub fn set_disliked(&mut self, path: &str, disliked: bool) -> Result<Track, String> {
        let weight = self.stored_weight(path)?;
        let weight = if disliked {
            weights::on_dislike(weight)
        } else {
            weight
        };

        self.write_weight(path, weight, disliked)?;
        self.track_by_path(path)
    }

    pub fn apply_play_event(&mut self, path: &str, event: PlayEvent) -> Result<Track, String> {
        let weight = self.stored_weight(path)?;
        let weight = match event {
            PlayEvent::Skip => weights::on_skip(weight),
            PlayEvent::Finish => weights::on_finish(weight),
        };

        self.write_weight(path, weight, self.disliked(path)?)?;
        self.track_by_path(path)
    }

    pub fn set_lyrics_path(
        &mut self,
        path: &str,
        lyrics_path: Option<&str>,
    ) -> Result<Track, String> {
        self.connection
            .execute(
                "UPDATE tracks SET lyrics_path = ?1 WHERE path = ?2",
                params![lyrics_path, path],
            )
            .map_err(|error| error.to_string())?;

        self.track_by_path(path)
    }

    pub fn set_replay_gain(&mut self, path: &str, gain: f32, peak: f32) -> Result<Track, String> {
        self.connection
            .execute(
                "UPDATE tracks SET replay_gain = ?1, replay_peak = ?2, replay_checked = 1
                 WHERE path = ?3",
                params![gain, peak, path],
            )
            .map_err(|error| error.to_string())?;

        self.track_by_path(path)
    }

    /// Stored weight with the time-based recovery already applied.
    fn stored_weight(&self, path: &str) -> Result<f64, String> {
        let (weight, changed_at): (f64, i64) = self
            .connection
            .query_row(
                "SELECT weight, weight_changed_at FROM tracks WHERE path = ?1",
                params![path],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|error| error.to_string())?;

        Ok(restored_weight(weight, changed_at))
    }

    fn disliked(&self, path: &str) -> Result<bool, String> {
        self.connection
            .query_row(
                "SELECT disliked FROM tracks WHERE path = ?1",
                params![path],
                |row| Ok(row.get::<_, i64>(0)? != 0),
            )
            .map_err(|error| error.to_string())
    }

    fn write_weight(&self, path: &str, weight: f64, disliked: bool) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE tracks SET weight = ?1, weight_changed_at = ?2, disliked = ?3
                 WHERE path = ?4",
                params![weight, now(), i64::from(disliked), path],
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    }

    pub fn albums(&self) -> Result<Vec<GroupSummary>, String> {
        self.summaries(
            "SELECT album, artist, COUNT(*) FROM tracks
             WHERE missing = 0 AND album <> ''
             GROUP BY album, artist
             ORDER BY album COLLATE NOCASE, artist COLLATE NOCASE",
        )
    }

    pub fn artists(&self) -> Result<Vec<GroupSummary>, String> {
        self.summaries(
            "SELECT artist, '', COUNT(*) FROM tracks
             WHERE missing = 0 AND artist <> ''
             GROUP BY artist
             ORDER BY artist COLLATE NOCASE",
        )
    }

    pub fn genres(&self) -> Result<Vec<GroupSummary>, String> {
        self.summaries(
            "SELECT genre, '', COUNT(*) FROM tracks
             WHERE missing = 0 AND genre <> ''
             GROUP BY genre
             ORDER BY genre COLLATE NOCASE",
        )
    }

    pub fn duplicates(&self) -> Result<Vec<DuplicateGroup>, String> {
        let mut statement = self
            .connection
            .prepare("SELECT title, artist, duration_ms, path FROM tracks WHERE missing = 0")
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(|error| error.to_string())?;

        let mut groups: HashMap<(String, String, i64), DuplicateGroup> = HashMap::new();

        for row in rows {
            let (title, artist, duration, path) = row.map_err(|error| error.to_string())?;

            if title.trim().is_empty() {
                continue;
            }

            let key = (title.to_lowercase(), artist.to_lowercase(), duration);
            groups
                .entry(key)
                .or_insert_with(|| DuplicateGroup {
                    title: title.clone(),
                    artist,
                    paths: Vec::new(),
                })
                .paths
                .push(path);
        }

        let mut result: Vec<DuplicateGroup> = groups
            .into_values()
            .filter(|group| group.paths.len() > 1)
            .collect();
        result.sort_by(|left, right| left.title.cmp(&right.title));

        Ok(result)
    }

    pub fn count(&self) -> Result<usize, String> {
        self.connection
            .query_row("SELECT COUNT(*) FROM tracks WHERE missing = 0", [], |row| {
                row.get::<_, i64>(0)
            })
            .map(|count| count as usize)
            .map_err(|error| error.to_string())
    }

    fn summaries(&self, sql: &str) -> Result<Vec<GroupSummary>, String> {
        let mut statement = self
            .connection
            .prepare(sql)
            .map_err(|error| error.to_string())?;

        let rows = statement
            .query_map([], |row| {
                Ok(GroupSummary {
                    name: row.get(0)?,
                    artist: row.get(1)?,
                    tracks: row.get::<_, i64>(2)? as usize,
                })
            })
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }
}

fn track_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get(0)?,
        path: row.get(1)?,
        title: row.get(2)?,
        artist: row.get(3)?,
        album: row.get(4)?,
        genre: row.get(5)?,
        year: row.get::<_, Option<i64>>(6)?.map(|year| year as u16),
        duration_ms: row.get::<_, i64>(7)? as u64,
        added_at: row.get(8)?,
        cover_kind: row.get(9)?,
        cover_ref: row.get(10)?,
        weight: restored_weight(row.get(11)?, row.get(12)?),
        favorite: row.get::<_, i64>(13)? != 0,
        disliked: row.get::<_, i64>(14)? != 0,
        lyrics_path: row.get(15)?,
        replay_gain: row.get(16)?,
        replay_peak: row.get(17)?,
        replay_checked: row.get::<_, i64>(18)? != 0,
        missing: row.get::<_, i64>(19)? != 0,
    })
}

fn restored_weight(weight: f64, changed_at: i64) -> f64 {
    if changed_at <= 0 {
        return weight;
    }

    let hours = (now() - changed_at).max(0) as f64 / 3600.0;

    weights::restore(weight, hours)
}

fn checked_name(name: &str) -> Result<&str, String> {
    let name = name.trim();

    if name.is_empty() {
        Err(String::from("playlist name is empty"))
    } else {
        Ok(name)
    }
}

fn search_key(title: &str, artist: &str, album: &str, genre: &str) -> String {
    format!("{title} {artist} {album} {genre}").to_lowercase()
}

fn root_pattern(root: &str) -> String {
    let trimmed = root.trim_end_matches(['/', '\\']);
    let separator = escape_like(std::path::MAIN_SEPARATOR_STR);

    format!("{}{separator}%", escape_like(trimmed))
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or_default()
}

#[derive(Default)]
struct ScanState {
    done: usize,
    total: usize,
    errors: usize,
}

/// Runs the database thread until `Shutdown`.
pub fn run(
    path: &Path,
    commands: Receiver<DbCommand>,
    events: Sender<LibraryEvent>,
    ready: std::sync::mpsc::Sender<Result<(), String>>,
) {
    let mut db = match Db::open(path) {
        Ok(db) => {
            let _ = ready.send(Ok(()));
            db
        }
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };

    let mut scan = ScanState::default();

    while let Ok(command) = commands.recv() {
        match command {
            DbCommand::BeginScan {
                roots,
                total: scan_total,
            } => match db.begin_scan(&roots, scan_total) {
                Ok(()) => {
                    scan = ScanState {
                        done: 0,
                        total: scan_total,
                        errors: 0,
                    };
                    let _ = events.send(LibraryEvent::ScanProgress {
                        done: scan.done,
                        total: scan.total,
                        errors: scan.errors,
                    });
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Batch {
                inputs,
                errors: scan_errors,
            } => {
                scan.errors = scan_errors;

                if let Err(error) = db.apply_batch(&inputs) {
                    let _ = events.send(LibraryEvent::Error(error));
                }

                scan.done += inputs.len();
                let _ = events.send(LibraryEvent::ScanProgress {
                    done: scan.done + scan.errors,
                    total: scan.total,
                    errors: scan.errors,
                });
            }
            DbCommand::FinishScan {
                errors: scan_errors,
                failed,
            } => {
                scan.errors = scan_errors;

                match db.finish_scan(&failed) {
                    Ok((added, removed)) => {
                        let _ = events.send(LibraryEvent::ScanFinished {
                            added,
                            removed,
                            errors: scan.errors,
                        });
                    }
                    Err(error) => {
                        let _ = events.send(LibraryEvent::Error(error));
                    }
                }
            }
            DbCommand::Tracks(filter) => match db.tracks(&filter) {
                Ok(tracks) => {
                    let _ = events.send(LibraryEvent::Tracks(tracks));
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::ResolvePaths(paths) => {
                let resolved = db.resolve_paths(&paths);
                let _ = events.send(LibraryEvent::ResolvedPaths(resolved));
            }
            DbCommand::Search {
                query,
                limit,
                generation,
            } => match db.search(&query, limit) {
                Ok(rows) => {
                    let _ = events.send(LibraryEvent::SearchResults { generation, rows });
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::DeleteTrack(path) => match db.delete_track(&path) {
                Ok(()) => refresh_playlists(&db, &events),
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Albums => match db.albums() {
                Ok(albums) => {
                    let _ = events.send(LibraryEvent::Albums(albums));
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Artists => match db.artists() {
                Ok(artists) => {
                    let _ = events.send(LibraryEvent::Artists(artists));
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Genres => match db.genres() {
                Ok(genres) => {
                    let _ = events.send(LibraryEvent::Genres(genres));
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Duplicates => match db.duplicates() {
                Ok(groups) => {
                    let _ = events.send(LibraryEvent::Duplicates(groups));
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Favorites => match db.favorites() {
                Ok(tracks) => {
                    let _ = events.send(LibraryEvent::Favorites(tracks));
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::Playlists => refresh_playlists(&db, &events),
            DbCommand::PlaylistTracks(id) => refresh_playlist(&db, &events, id),
            DbCommand::CreatePlaylist(name) => match db.create_playlist(&name) {
                Ok(id) => {
                    let _ = events.send(LibraryEvent::PlaylistCreated(id));
                    refresh_playlists(&db, &events);
                }
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::RenamePlaylist { id, name } => match db.rename_playlist(id, &name) {
                Ok(()) => refresh_playlists(&db, &events),
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::DeletePlaylist(id) => match db.delete_playlist(id) {
                Ok(()) => refresh_playlists(&db, &events),
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::SetPlaylistOrder(ids) => match db.set_playlist_order(&ids) {
                Ok(()) => refresh_playlists(&db, &events),
                Err(error) => {
                    let _ = events.send(LibraryEvent::Error(error));
                }
            },
            DbCommand::SetPlaylistIcon { id, path } => {
                match db.set_playlist_icon(id, path.as_deref()) {
                    Ok(()) => refresh_playlists(&db, &events),
                    Err(error) => {
                        let _ = events.send(LibraryEvent::Error(error));
                    }
                }
            }
            DbCommand::AddToPlaylist { playlist_id, path } => {
                match db.add_to_playlist(playlist_id, &path) {
                    Ok(()) => {
                        refresh_playlists(&db, &events);
                        refresh_playlist(&db, &events, playlist_id);
                    }
                    Err(error) => {
                        let _ = events.send(LibraryEvent::Error(error));
                    }
                }
            }
            DbCommand::RemoveFromPlaylist { playlist_id, path } => {
                match db.remove_from_playlist(playlist_id, &path) {
                    Ok(()) => {
                        refresh_playlists(&db, &events);
                        refresh_playlist(&db, &events, playlist_id);
                    }
                    Err(error) => {
                        let _ = events.send(LibraryEvent::Error(error));
                    }
                }
            }
            DbCommand::SetFavorite { path, favorite } => {
                if db.track_by_path(&path).is_ok() {
                    send_track(db.set_favorite(&path, favorite), &events);
                }
            }
            DbCommand::SetDisliked { path, disliked } => {
                if db.track_by_path(&path).is_ok() {
                    send_track(db.set_disliked(&path, disliked), &events);
                }
            }
            DbCommand::ApplyPlayEvent { path, event } => {
                if db.track_by_path(&path).is_ok() {
                    send_track(db.apply_play_event(&path, event), &events);
                }
            }
            DbCommand::SetLyricsPath { path, lyrics_path } => {
                if db.track_by_path(&path).is_ok() {
                    send_track(db.set_lyrics_path(&path, lyrics_path.as_deref()), &events);
                }
            }
            DbCommand::SetReplayGain { path, gain, peak } => {
                if db.track_by_path(&path).is_ok() {
                    send_track(db.set_replay_gain(&path, gain, peak), &events);
                }
            }
            DbCommand::Shutdown => break,
        }
    }
}

fn refresh_playlists(db: &Db, events: &Sender<LibraryEvent>) {
    match db.playlists() {
        Ok(playlists) => {
            let _ = events.send(LibraryEvent::Playlists(playlists));
        }
        Err(error) => {
            let _ = events.send(LibraryEvent::Error(error));
        }
    }
}

fn refresh_playlist(db: &Db, events: &Sender<LibraryEvent>, id: i64) {
    match db.playlist_tracks(id) {
        Ok(tracks) => {
            let _ = events.send(LibraryEvent::PlaylistTracks { id, tracks });
        }
        Err(error) => {
            let _ = events.send(LibraryEvent::Error(error));
        }
    }
}

fn send_track(result: Result<Track, String>, events: &Sender<LibraryEvent>) {
    match result {
        Ok(track) => {
            let _ = events.send(LibraryEvent::TrackUpdated(Box::new(track)));
        }
        Err(error) => {
            let _ = events.send(LibraryEvent::Error(error));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(title: &str, artist: &str, album: &str) -> TrackInput {
        TrackInput {
            path: format!("/music/{artist}/{title}.mp3"),
            title: title.to_owned(),
            artist: artist.to_owned(),
            album: album.to_owned(),
            genre: String::from("Rock"),
            year: Some(2020),
            duration_ms: 180_000,
            mtime: 0,
            size: 1_000,
            cover_kind: String::from("none"),
            cover_ref: None,
            replay_gain: None,
            replay_peak: None,
            replay_checked: false,
        }
    }

    #[test]
    fn resolve_paths_uses_the_whole_library() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("One", "Band", "Album"), input("Two", "Band", "Album")])
            .unwrap();

        let filter = TrackFilter {
            search: String::from("One"),
            ..TrackFilter::default()
        };
        let visible = db.tracks(&filter).unwrap();
        assert_eq!(visible.len(), 1);

        let resolved = db.resolve_paths(&[
            String::from("/music/Band/Two.mp3"),
            String::from("/music/Band/Ghost.mp3"),
        ]);

        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].0, "/music/Band/Two.mp3");
        let track = resolved[0].1.as_ref().expect("library row");
        assert_eq!(track.title, "Two");
        assert_eq!(track.artist, "Band");
        assert_eq!(track.id, 2);
        assert!(resolved[1].1.is_none());
    }

    #[test]
    fn sorts_tracks_by_title() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("Beta", "X", "A")]).unwrap();
        db.apply_batch(&[input("Alpha", "X", "A")]).unwrap();

        let tracks = db
            .tracks(&TrackFilter {
                sort: SortKey::Title,
                ..TrackFilter::default()
            })
            .unwrap();

        assert_eq!(tracks[0].title, "Alpha");
        assert_eq!(tracks[1].title, "Beta");
    }

    #[test]
    fn search_ignores_case_for_russian() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("Песня о Родине", "Кино", "Группа крови")])
            .unwrap();

        let tracks = db
            .tracks(&TrackFilter {
                search: String::from("ПЕСНЯ"),
                ..TrackFilter::default()
            })
            .unwrap();

        assert_eq!(tracks.len(), 1);
    }

    #[test]
    fn search_returns_limited_rows_and_skips_missing() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[
            input("One", "Band", "Album"),
            input("Two", "Band", "Album"),
            input("Three", "Band", "Album"),
            input("Four", "Band", "Album"),
        ])
        .unwrap();

        let rows = db.search("band", 2).unwrap();
        assert_eq!(rows.len(), 2, "the limit must cap the result set");
        assert!(rows.iter().all(|track| track.artist == "Band"));

        let empty = db.search("   ", 10).unwrap();
        assert!(empty.is_empty(), "a blank query must not search");

        let separator = std::path::MAIN_SEPARATOR;
        let mut gone = input("Gone", "Band", "Album");
        gone.path = format!("{separator}music{separator}Gone.mp3");
        db.apply_batch(&[gone]).unwrap();

        db.begin_scan(&[PathBuf::from(format!("{separator}music"))], 0)
            .unwrap();
        db.finish_scan(&[]).unwrap();

        let missing = db.search("gone", 10).unwrap();
        assert!(missing.is_empty(), "a missing file must not be searchable");
    }

    #[test]
    fn delete_track_removes_row_and_links_but_keeps_file() {
        let root =
            std::env::temp_dir().join(format!("opsm-delete-{}-{}", std::process::id(), now()));
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("Kept.mp3");
        std::fs::write(&file, b"audio").unwrap();

        let mut db = Db::open_in_memory().unwrap();
        let path = file.to_string_lossy().to_string();
        let mut track = input("Kept", "Band", "Album");
        track.path = path.clone();
        db.apply_batch(&[track]).unwrap();
        let playlist = db.create_playlist("List").unwrap();
        db.add_to_playlist(playlist, &path).unwrap();
        db.set_favorite(&path, true).unwrap();

        db.delete_track(&path).unwrap();

        assert!(db.track_by_path(&path).is_err(), "the row must be gone");
        assert!(db.favorites().unwrap().is_empty(), "no stale favorite");
        assert!(
            db.playlist_tracks(playlist).unwrap().is_empty(),
            "playlist links must be removed too"
        );
        assert!(file.exists(), "the audio file must stay on disk");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn finds_duplicates_without_deleting_anything() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("Song", "Band", "Album")]).unwrap();

        let mut second = input("Song", "Band", "Album");
        second.path = String::from("/music/other/Song.mp3");
        db.apply_batch(&[second]).unwrap();

        let groups = db.duplicates().unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].paths.len(), 2);
        assert_eq!(db.count().unwrap(), 2);
    }

    #[test]
    fn scan_keeps_tracks_under_sibling_root() {
        let separator = std::path::MAIN_SEPARATOR;
        let root = std::path::PathBuf::from(format!("{separator}Music"));
        let inside = input("Inside", "Band", "Album");
        let mut inside = inside;
        inside.path = format!("{separator}Music{separator}inside.mp3");

        let mut sibling = input("Sibling", "Band", "Album");
        sibling.path = format!("{separator}Music Videos{separator}outside.mp3");

        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[inside.clone(), sibling]).unwrap();
        db.begin_scan(&[root], 1).unwrap();
        db.apply_batch(&[inside]).unwrap();
        db.finish_scan(&[]).unwrap();

        assert_eq!(db.count().unwrap(), 2);
    }

    #[test]
    fn scan_keeps_files_that_failed_to_parse() {
        let root = std::path::PathBuf::from(format!("{}Music", std::path::MAIN_SEPARATOR));
        let mut kept = input("Kept", "Band", "Album");
        kept.path = format!(
            "{}Music{}kept.mp3",
            std::path::MAIN_SEPARATOR,
            std::path::MAIN_SEPARATOR
        );

        let mut scanned = input("Scanned", "Band", "Album");
        scanned.path = format!(
            "{}Music{}scanned.mp3",
            std::path::MAIN_SEPARATOR,
            std::path::MAIN_SEPARATOR
        );

        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[kept.clone(), scanned.clone()]).unwrap();
        db.begin_scan(&[root], 2).unwrap();
        db.apply_batch(&[scanned]).unwrap();
        db.finish_scan(&[kept.path.clone()]).unwrap();

        assert_eq!(db.count().unwrap(), 2);
    }

    #[test]
    fn search_treats_wildcards_literally() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("50% off", "Band", "Album")])
            .unwrap();
        db.apply_batch(&[input("a_b", "Band", "Album")]).unwrap();

        let percent = db
            .tracks(&TrackFilter {
                search: String::from("50%"),
                ..TrackFilter::default()
            })
            .unwrap();
        assert_eq!(percent.len(), 1);

        let underscore = db
            .tracks(&TrackFilter {
                search: String::from("a_b"),
                ..TrackFilter::default()
            })
            .unwrap();
        assert_eq!(underscore.len(), 1);
    }

    #[test]
    fn second_scan_is_rejected_while_first_runs() {
        let mut db = Db::open_in_memory().unwrap();
        let root = std::path::PathBuf::from(format!("{}Music", std::path::MAIN_SEPARATOR));

        db.begin_scan(std::slice::from_ref(&root), 0).unwrap();
        assert!(db.begin_scan(&[root], 0).is_err());
    }

    #[test]
    fn aggregates_albums_and_artists() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("One", "Band", "Album")]).unwrap();
        db.apply_batch(&[input("Two", "Band", "Album")]).unwrap();
        db.apply_batch(&[input("Three", "Other", "Solo")]).unwrap();

        let albums = db.albums().unwrap();
        assert_eq!(albums.len(), 2);
        assert_eq!(
            albums
                .iter()
                .find(|album| album.name == "Album")
                .unwrap()
                .tracks,
            2
        );

        let artists = db.artists().unwrap();
        assert_eq!(
            artists
                .iter()
                .find(|artist| artist.name == "Band")
                .unwrap()
                .tracks,
            2
        );
    }

    fn temp_database(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("opsm-{name}-{}-{}.db", std::process::id(), now()))
    }

    fn remove_database(path: &Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn upgrades_database_from_stage_four() {
        let path = temp_database("migrate");
        {
            let connection = Connection::open(&path).unwrap();
            connection
                .execute_batch(
                    "CREATE TABLE tracks (
                        id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE, title TEXT NOT NULL,
                        artist TEXT NOT NULL, album TEXT NOT NULL, genre TEXT NOT NULL,
                        year INTEGER, duration_ms INTEGER NOT NULL, added_at INTEGER NOT NULL,
                        mtime INTEGER NOT NULL, size INTEGER NOT NULL, search_key TEXT NOT NULL,
                        cover_kind TEXT NOT NULL, cover_ref TEXT
                     );
                     CREATE TABLE folders (
                        id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE, added_at INTEGER NOT NULL
                     );
                     INSERT INTO tracks VALUES
                        (1, '/music/a.mp3', 'A', 'B', 'C', 'Rock', 2020, 1000, 1, 0, 0,
                         'a b c rock', 'none', NULL);",
                )
                .unwrap();
        }

        let mut db = Db::open(&path).unwrap();
        let tracks = db.tracks(&TrackFilter::default()).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].weight, 1.0);
        assert!(!tracks[0].favorite);
        assert!(!tracks[0].disliked);
        assert!(tracks[0].lyrics_path.is_none());
        assert!(db.create_playlist("Дорога").is_ok());

        drop(db);
        remove_database(&path);
    }

    #[test]
    fn playlists_keep_order_and_surface_missing_files() {
        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[input("One", "Band", "Album"), input("Two", "Band", "Album")])
            .unwrap();

        let id = db.create_playlist("Дорога").unwrap();
        db.add_to_playlist(id, "/music/Band/One.mp3").unwrap();
        db.add_to_playlist(id, "/music/Band/Two.mp3").unwrap();
        db.add_to_playlist(id, "/music/Band/One.mp3").unwrap();

        let tracks = db.playlist_tracks(id).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "One");
        assert_eq!(tracks[1].title, "Two");
        assert_eq!(db.playlists().unwrap()[0].tracks, 2);

        db.rename_playlist(id, "Trip").unwrap();
        assert_eq!(db.playlists().unwrap()[0].name, "Trip");

        db.remove_from_playlist(id, "/music/Band/Two.mp3").unwrap();
        assert_eq!(db.playlist_tracks(id).unwrap().len(), 1);

        db.delete_playlist(id).unwrap();
        assert!(db.playlists().unwrap().is_empty());

        let id = db.create_playlist("Дорога").unwrap();
        db.add_to_playlist(id, "/music/Band/One.mp3").unwrap();
        db.connection
            .execute("DELETE FROM tracks WHERE path = '/music/Band/One.mp3'", [])
            .unwrap();

        let tracks = db.playlist_tracks(id).unwrap();
        assert_eq!(tracks.len(), 1);
        assert!(tracks[0].missing);
        assert!(tracks[0].title.is_empty());

        db.apply_batch(&[input("One", "Band", "Album")]).unwrap();
        let tracks = db.playlist_tracks(id).unwrap();
        assert!(!tracks[0].missing);
        assert_eq!(tracks[0].title, "One");
    }

    #[test]
    fn playlist_order_survives_restart() {
        let path =
            std::env::temp_dir().join(format!("opsm-playlist-order-{}.db", std::process::id()));
        remove_database(&path);

        let (alpha, beta, gamma) = {
            let mut db = Db::open(&path).unwrap();
            let alpha = db.create_playlist("Альфа").unwrap();
            let beta = db.create_playlist("Бета").unwrap();
            let gamma = db.create_playlist("Гамма").unwrap();
            db.set_playlist_order(&[gamma, alpha, beta]).unwrap();
            (alpha, beta, gamma)
        };

        let db = Db::open(&path).unwrap();
        let order: Vec<i64> = db.playlists().unwrap().iter().map(|p| p.id).collect();
        assert_eq!(
            order,
            vec![gamma, alpha, beta],
            "the playlist order must survive a restart"
        );

        drop(db);
        remove_database(&path);
    }

    #[test]
    fn playlist_icon_roundtrip() {
        let mut db = Db::open_in_memory().unwrap();
        let id = db.create_playlist("Дорога").unwrap();

        db.set_playlist_icon(id, Some("/icons/summer.png")).unwrap();
        assert_eq!(
            db.playlists().unwrap()[0].icon_path.as_deref(),
            Some("/icons/summer.png")
        );

        db.set_playlist_icon(id, None).unwrap();
        assert!(
            db.playlists().unwrap()[0].icon_path.is_none(),
            "a reset must clear the custom icon"
        );
    }

    #[test]
    fn playlist_covers_are_limited_to_four() {
        let mut db = Db::open_in_memory().unwrap();
        let mut inputs = Vec::new();
        for title in ["One", "Two", "Three", "Four", "Five"] {
            let mut track = input(title, "Band", "Album");
            track.cover_kind = String::from("image");
            track.cover_ref = Some(format!("/covers/{title}.png"));
            inputs.push(track);
        }
        db.apply_batch(&inputs).unwrap();

        let id = db.create_playlist("Дорога").unwrap();
        for track in &inputs {
            db.add_to_playlist(id, &track.path).unwrap();
        }

        let covers = db.playlists().unwrap()[0].covers.clone();
        assert_eq!(covers.len(), 4, "at most four covers make the mosaic");
        assert_eq!(covers[0], "/covers/One.png");
        assert_eq!(covers[3], "/covers/Four.png");
    }

    #[test]
    fn playlist_columns_migrate_from_an_old_database() {
        let path =
            std::env::temp_dir().join(format!("opsm-playlist-migrate-{}.db", std::process::id()));
        remove_database(&path);

        {
            let connection = Connection::open(&path).unwrap();
            connection
                .execute_batch(
                    "CREATE TABLE playlists (
                        id INTEGER PRIMARY KEY,
                        name TEXT NOT NULL,
                        created_at INTEGER NOT NULL
                     );
                     INSERT INTO playlists (name, created_at) VALUES ('Старый', 1);",
                )
                .unwrap();
        }

        {
            let db = Db::open(&path).unwrap();
            let playlists = db.playlists().unwrap();
            assert_eq!(playlists.len(), 1);
            assert!(playlists[0].icon_path.is_none());
            assert!(playlists[0].covers.is_empty());
        }

        remove_database(&path);
    }

    #[test]
    fn favorites_kept_when_file_disappears() {
        let separator = std::path::MAIN_SEPARATOR;
        let root = std::path::PathBuf::from(format!("{separator}Music"));
        let mut track = input("Kept", "Band", "Album");
        track.path = format!("{separator}Music{separator}Kept.mp3");

        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[track.clone()]).unwrap();
        db.set_favorite(&track.path, true).unwrap();
        db.set_lyrics_path(&track.path, Some("/music/Band/Kept.lrc"))
            .unwrap();

        db.begin_scan(std::slice::from_ref(&root), 0).unwrap();
        db.finish_scan(&[]).unwrap();

        assert_eq!(db.count().unwrap(), 0);
        assert!(db.tracks(&TrackFilter::default()).unwrap().is_empty());

        let favorites = db.favorites().unwrap();
        assert_eq!(favorites.len(), 1);
        assert!(favorites[0].missing);
        assert!(favorites[0].favorite);
        assert_eq!(
            favorites[0].lyrics_path.as_deref(),
            Some("/music/Band/Kept.lrc")
        );

        db.begin_scan(&[root], 1).unwrap();
        db.apply_batch(&[track]).unwrap();
        db.finish_scan(&[]).unwrap();

        let favorites = db.favorites().unwrap();
        assert_eq!(favorites.len(), 1);
        assert!(!favorites[0].missing);
        assert!(favorites[0].favorite);
    }

    #[test]
    fn playlist_marks_missing_after_scan() {
        let separator = std::path::MAIN_SEPARATOR;
        let root = std::path::PathBuf::from(format!("{separator}Music"));
        let mut track = input("Kept", "Band", "Album");
        track.path = format!("{separator}Music{separator}Kept.mp3");

        let mut db = Db::open_in_memory().unwrap();
        db.apply_batch(&[track.clone()]).unwrap();
        let id = db.create_playlist("Дорога").unwrap();
        db.add_to_playlist(id, &track.path).unwrap();

        db.begin_scan(std::slice::from_ref(&root), 0).unwrap();
        db.finish_scan(&[]).unwrap();

        let tracks = db.playlist_tracks(id).unwrap();
        assert_eq!(tracks.len(), 1);
        assert!(
            tracks[0].missing,
            "a playlist item must point at the row left by the scan"
        );

        db.begin_scan(std::slice::from_ref(&root), 1).unwrap();
        db.apply_batch(&[track]).unwrap();
        db.finish_scan(&[]).unwrap();

        assert!(!db.playlist_tracks(id).unwrap()[0].missing);
    }

    #[test]
    fn playlist_name_cannot_be_empty() {
        let mut db = Db::open_in_memory().unwrap();
        assert!(db.create_playlist("   ").is_err());
    }

    #[test]
    fn favorite_dislike_and_weight_events_persist() {
        let mut db = Db::open_in_memory().unwrap();
        let track = input("One", "Band", "Album");
        db.apply_batch(std::slice::from_ref(&track)).unwrap();

        let liked = db.set_favorite(&track.path, true).unwrap();
        assert!(liked.favorite);
        assert_eq!(db.favorites().unwrap().len(), 1);

        let unliked = db.set_favorite(&track.path, false).unwrap();
        assert!(!unliked.favorite);
        assert!(db.favorites().unwrap().is_empty());

        let disliked = db.set_disliked(&track.path, true).unwrap();
        assert!(disliked.disliked);
        assert!(disliked.weight < 1.0);

        let cleared = db.set_disliked(&track.path, false).unwrap();
        assert!(!cleared.disliked);

        let skipped = db.apply_play_event(&track.path, PlayEvent::Skip).unwrap();
        assert!(skipped.weight < cleared.weight);

        let finished = db.apply_play_event(&track.path, PlayEvent::Finish).unwrap();
        assert!(finished.weight > skipped.weight);
    }

    #[test]
    fn weight_recovers_over_time_without_playback() {
        let mut db = Db::open_in_memory().unwrap();
        let track = input("One", "Band", "Album");
        db.apply_batch(std::slice::from_ref(&track)).unwrap();
        db.connection
            .execute(
                "UPDATE tracks SET weight = 0.2, weight_changed_at = ?1 WHERE path = ?2",
                params![now() - 2 * 86_400, track.path],
            )
            .unwrap();

        let tracks = db.tracks(&TrackFilter::default()).unwrap();
        assert!(tracks[0].weight > 0.2);
        assert!(tracks[0].weight < 1.0);
    }

    #[test]
    fn manual_lyrics_path_is_stored() {
        let mut db = Db::open_in_memory().unwrap();
        let track = input("One", "Band", "Album");
        db.apply_batch(std::slice::from_ref(&track)).unwrap();

        let updated = db
            .set_lyrics_path(&track.path, Some("/lyrics/one.lrc"))
            .unwrap();
        assert_eq!(updated.lyrics_path.as_deref(), Some("/lyrics/one.lrc"));

        let cleared = db.set_lyrics_path(&track.path, None).unwrap();
        assert!(cleared.lyrics_path.is_none());
    }
}
