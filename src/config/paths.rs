use std::path::PathBuf;

use directories::ProjectDirs;

/// Per-user configuration directory, following each OS's convention.
pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("", "Abyssus", "Littera").map(|dirs| dirs.config_dir().to_path_buf())
}

/// Per-user data directory, for the mail cache.
pub fn data_dir() -> Option<PathBuf> {
    ProjectDirs::from("", "Abyssus", "Littera").map(|dirs| dirs.data_local_dir().to_path_buf())
}
