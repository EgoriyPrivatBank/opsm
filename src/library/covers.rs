//! Cover lookup: embedded tag picture, sidecar file, or nothing.

use std::path::{Path, PathBuf};

use lofty::picture::PictureType;
use lofty::tag::Tag;

const SIDECAR_NAMES: [&str; 6] = [
    "cover.jpg",
    "cover.jpeg",
    "cover.png",
    "folder.jpg",
    "folder.jpeg",
    "front.png",
];

pub struct CoverStore {
    directory: PathBuf,
}

impl CoverStore {
    pub fn new(directory: &Path) -> Self {
        let _ = std::fs::create_dir_all(directory);

        Self {
            directory: directory.to_path_buf(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.directory
    }

    /// Returns the cover kind and reference for a track.
    pub fn resolve(&self, track: &Path, tag: Option<&Tag>) -> (String, Option<String>) {
        if let Some(tag) = tag
            && let Some(picture) = tag
                .pictures()
                .iter()
                .find(|picture| picture.pic_type() == PictureType::CoverFront)
                .or_else(|| tag.pictures().first())
            && let Some(cached) = self.store(picture.data())
        {
            return (
                String::from("embedded"),
                Some(cached.to_string_lossy().into_owned()),
            );
        }

        if let Some(sidecar) = track.parent().and_then(Self::sidecar) {
            return (
                String::from("folder"),
                Some(sidecar.to_string_lossy().into_owned()),
            );
        }

        (String::from("none"), None)
    }

    /// Looks for a cover image next to the track, case-insensitively.
    pub fn sidecar(folder: &Path) -> Option<PathBuf> {
        let entries = std::fs::read_dir(folder).ok()?;

        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();

            if SIDECAR_NAMES.contains(&name.as_str()) {
                return Some(entry.path());
            }
        }

        None
    }

    /// Writes an embedded picture into the cover cache and returns its path.
    /// Identical art is stored once; oversized or malformed data is rejected.
    pub fn store(&self, bytes: &[u8]) -> Option<PathBuf> {
        const MAX_COVER_BYTES: usize = 10 * 1024 * 1024;

        if bytes.len() > MAX_COVER_BYTES {
            log::warn!("covers: skipping embedded picture larger than 10 MB");
            return None;
        }

        let extension = match bytes {
            [0xFF, 0xD8, ..] => "jpg",
            [0x89, b'P', b'N', b'G', ..] => "png",
            _ => return None,
        };

        let name = format!("{}.{}", fingerprint(bytes), extension);
        let path = self.directory.join(name);

        if path.exists() {
            return Some(path);
        }

        match std::fs::write(&path, bytes) {
            Ok(()) => Some(path),
            Err(error) => {
                log::warn!("covers: cannot write {}: {error}", path.display());
                None
            }
        }
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    // FNV-1a over the picture bytes: identical album art is stored once.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;

    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }

    format!("{hash:016x}")
}
