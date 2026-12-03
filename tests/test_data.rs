//! Generated test libraries for scanner and GUI scenarios.
//!
//! Every set is written into its own temporary directory, so a test can point
//! the library there and remove the whole thing afterwards.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Number of tracks in the stress set.
pub const MANY_TRACKS: usize = 10_000;

/// Paths of one generated test library.
pub struct TestLibrary {
    pub root: PathBuf,
    pub empty: PathBuf,
    pub many: PathBuf,
    pub edge: PathBuf,
}

/// Writes all test sets under `root` and returns their paths.
pub fn generate(root: &Path) -> std::io::Result<TestLibrary> {
    let empty = root.join("empty");
    let many = root.join("many");
    let edge = root.join("edge");
    fs::create_dir_all(&empty)?;
    fs::create_dir_all(&many)?;
    fs::create_dir_all(&edge)?;

    for index in 0..MANY_TRACKS {
        write_tiny_wav(&many.join(format!("track-{index:05}.wav")))?;
    }

    let long = "Very long track title ".repeat(8);
    let long = format!("{}.wav", long.trim_end());
    write_tiny_wav(&edge.join(&long))?;
    write_tiny_wav(&edge.join("Песня о Родине.wav"))?;
    write_tiny_wav(&edge.join("no-tags.wav"))?;
    let mut broken = fs::File::create(edge.join("broken.mp3"))?;
    broken.write_all(b"this is not an audio stream")?;

    Ok(TestLibrary {
        root: root.to_path_buf(),
        empty,
        many,
        edge,
    })
}

/// Returns a fresh temporary directory for a generated library.
pub fn unique_root() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);

    std::env::temp_dir().join(format!("opsm-test-data-{}-{nanos}", std::process::id()))
}

/// A valid PCM WAV with no samples: enough for the scanner, cheap to write.
fn write_tiny_wav(path: &Path) -> std::io::Result<()> {
    let data_len: u32 = 0;
    let mut header = Vec::with_capacity(44);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&(36 + data_len).to_le_bytes());
    header.extend_from_slice(b"WAVEfmt ");
    header.extend_from_slice(&16u32.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&8_000u32.to_le_bytes());
    header.extend_from_slice(&8_000u32.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&8u16.to_le_bytes());
    header.extend_from_slice(b"data");
    header.extend_from_slice(&data_len.to_le_bytes());

    fs::write(path, header)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data() {
        let root = unique_root();
        let library = generate(&root).expect("generated library");

        assert_eq!(
            fs::read_dir(&library.empty).expect("empty set").count(),
            0,
            "the empty set must stay empty"
        );

        assert_eq!(
            fs::read_dir(&library.many).expect("stress set").count(),
            MANY_TRACKS,
            "the stress set must hold {MANY_TRACKS} tracks"
        );
        assert!(library.many.join("track-00000.wav").exists());
        assert!(library.many.join("track-09999.wav").exists());

        let names: Vec<String> = fs::read_dir(&library.edge)
            .expect("edge set")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert!(
            names
                .iter()
                .any(|name| name.starts_with("Very long track title ")),
            "the edge set needs a very long name: {names:?}"
        );
        assert!(names.iter().any(|name| name.contains("Песня о Родине")));
        assert!(names.iter().any(|name| name == "no-tags.wav"));
        assert!(names.iter().any(|name| name == "broken.mp3"));
        assert!(
            names
                .iter()
                .any(|name| name.chars().count() > 100 && name.starts_with("Very long")),
            "the long name must stay long: {names:?}"
        );

        let broken = fs::read(library.edge.join("broken.mp3")).expect("broken file");
        assert_ne!(&broken[..4], b"RIFF", "the broken file must not be audio");

        fs::remove_dir_all(&library.root).expect("cleanup");
    }
}
