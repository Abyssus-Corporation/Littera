use std::path::PathBuf;

use directories::ProjectDirs;

/// Per-user configuration directory, following each OS's convention.
pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("", "Abyssus", "Littera").map(|dirs| dirs.config_dir().to_path_buf())
}
