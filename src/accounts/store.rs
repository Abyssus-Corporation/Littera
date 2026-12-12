//! The list of accounts, as JSON in the config directory.

use std::{fs, io, path::PathBuf};

use crate::{config::paths::config_dir, mail::models::Account};

fn file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("accounts.json"))
}

/// A missing file means no accounts. A damaged one is kept aside, not overwritten.
pub fn load() -> Vec<Account> {
    let Some(path) = file() else {
        return Vec::new();
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_else(|error| {
        eprintln!("ignoring unreadable account list: {error}");
        let _ = fs::rename(&path, path.with_extension("json.bak"));
        Vec::new()
    })
}

pub fn save(accounts: &[Account]) -> io::Result<()> {
    let path = file().ok_or_else(|| io::Error::other("no config directory"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // Write then rename, so a crash cannot leave a half-written list.
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(accounts)?)?;
    fs::rename(temporary, path)
}
