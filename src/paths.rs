//! Paths for data, settings and caches.

use std::path::{Path, PathBuf};

/// Portable builds keep everything next to the executable when `portable.txt` exists.
pub fn portable_dir() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?.to_path_buf();

    directory
        .join("portable.txt")
        .is_file()
        .then_some(directory)
}

pub fn data_dir() -> PathBuf {
    if let Some(directory) = portable_dir() {
        return directory;
    }

    #[cfg(windows)]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("OPSM");
    }

    #[cfg(not(windows))]
    {
        if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(config).join("opsm");
        }

        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join("opsm");
        }
    }

    PathBuf::from(".")
}

pub fn database_path() -> PathBuf {
    data_dir().join("library.db")
}

pub fn covers_dir() -> PathBuf {
    data_dir().join("covers")
}

pub fn themes_dir() -> PathBuf {
    data_dir().join("themes")
}

pub fn ensure_directory(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))
}
