//! Telling copies of the app apart, so new mail is announced once.

use std::fs::{self, File};

use super::paths::data_dir;

/// `Some` for the first running copy, for as long as the file is kept open.
pub fn claim() -> Option<File> {
    let dir = data_dir()?;
    fs::create_dir_all(&dir).ok()?;
    let file = File::create(dir.join("instance.lock")).ok()?;
    file.try_lock().ok()?;
    Some(file)
}
