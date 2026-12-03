//! SQLite storage for tracks and folders.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crossbeam_channel::{Receiver, Sender};
use rusqlite::{Connection, params};

use crate::library::{
    DbCommand, DuplicateGroup, GroupSummary, LibraryEvent, SortKey, Track, TrackFilter, TrackInput,
};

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
            .execute_batch("PRAGMA journal_mode = WAL;")
            .map_err(|error| error.to_string())?;

        let db = Self {
            connection,
            before_count: 0,
            roots: Vec::new(),
            scanning: false,
        };
        db.create_schema()?;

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
                    cover_ref TEXT
                 );
                 CREATE INDEX IF NOT EXISTS tracks_artist ON tracks(artist);
                 CREATE INDEX IF NOT EXISTS tracks_album ON tracks(album);
                 CREATE TABLE IF NOT EXISTS folders (
                    id INTEGER PRIMARY KEY,
                    path TEXT NOT NULL UNIQUE,
                    added_at INTEGER NOT NULL
                 );
                 CREATE TEMP TABLE IF NOT EXISTS scan_seen (path TEXT PRIMARY KEY);",
            )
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
                         mtime, size, search_key, cover_kind, cover_ref)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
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
                        cover_ref = excluded.cover_ref",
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
            "DELETE FROM tracks
             WHERE path NOT IN (SELECT path FROM scan_seen)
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
            "SELECT id, path, title, artist, album, genre, year, duration_ms, added_at,
                    cover_kind, cover_ref
             FROM tracks
             WHERE search_key LIKE ?1 ESCAPE '\\'
             ORDER BY {order} {direction}, title COLLATE NOCASE"
        );

        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| error.to_string())?;

        let pattern = format!("%{}%", escape_like(&filter.search.to_lowercase()));
        let rows = statement
            .query_map(params![pattern], |row| {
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
                })
            })
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    pub fn albums(&self) -> Result<Vec<GroupSummary>, String> {
        self.summaries(
            "SELECT album, artist, COUNT(*) FROM tracks
             WHERE album <> ''
             GROUP BY album, artist
             ORDER BY album COLLATE NOCASE, artist COLLATE NOCASE",
        )
    }

    pub fn artists(&self) -> Result<Vec<GroupSummary>, String> {
        self.summaries(
            "SELECT artist, '', COUNT(*) FROM tracks
             WHERE artist <> ''
             GROUP BY artist
             ORDER BY artist COLLATE NOCASE",
        )
    }

    pub fn genres(&self) -> Result<Vec<GroupSummary>, String> {
        self.summaries(
            "SELECT genre, '', COUNT(*) FROM tracks
             WHERE genre <> ''
             GROUP BY genre
             ORDER BY genre COLLATE NOCASE",
        )
    }

    pub fn duplicates(&self) -> Result<Vec<DuplicateGroup>, String> {
        let mut statement = self
            .connection
            .prepare("SELECT title, artist, duration_ms, path FROM tracks")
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
            .query_row("SELECT COUNT(*) FROM tracks", [], |row| {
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
            DbCommand::Shutdown => break,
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
        }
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
}
