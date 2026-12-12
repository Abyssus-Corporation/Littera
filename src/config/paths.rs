use std::path::PathBuf;

use directories::ProjectDirs;

/// Per-user configuration directory, following each OS's convention.
pub fn config_dir() -> Option<PathBuf> {
    dir("config", |dirs| dirs.config_dir().to_path_buf())
}

/// Per-user data directory, for the mail cache.
pub fn data_dir() -> Option<PathBuf> {
    dir("data", |dirs| dirs.data_local_dir().to_path_buf())
}

fn dir(name: &str, pick: fn(&ProjectDirs) -> PathBuf) -> Option<PathBuf> {
    // Tests must never see the accounts and mail of whoever runs them.
    if cfg!(test) {
        let unique = format!("littera-{}-{name}", std::process::id());
        return Some(std::env::temp_dir().join(unique));
    }
    ProjectDirs::from("", "Abyssus", "Littera").map(|dirs| pick(&dirs))
}
