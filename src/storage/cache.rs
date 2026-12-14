//! Cached mail, so the app opens instantly and works offline. Raw messages are stored
//! unencrypted, readable only by the current user.

use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    config::paths::data_dir,
    mail::models::{Account, folder_key},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flags {
    pub unread: bool,
    pub flagged: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Index {
    pub uid_validity: Option<u32>,
    pub flags: HashMap<u32, Flags>,
}

/// One account's cache.
#[derive(Clone)]
pub struct Cache {
    root: PathBuf,
}

impl Cache {
    pub fn for_account(account: &Account) -> Option<Self> {
        let name: String = format!("{}_{}", account.email, account.imap.host)
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || "@.-".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        Some(Self::at(data_dir()?.join("mail").join(name)))
    }

    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    /// Server names of the folders, with their labels and roles, as last listed.
    pub fn folders(&self) -> Option<Vec<(String, String, Option<u8>)>> {
        read_json(&self.root.join("folders.json"))
    }

    pub fn save_folders(&self, folders: &[(String, String, Option<u8>)]) -> io::Result<()> {
        self.write(
            &self.root.join("folders.json"),
            &serde_json::to_vec(folders)?,
        )
    }

    pub fn index(&self, folder: &str) -> Index {
        read_json(&self.dir(folder).join("index.json")).unwrap_or_default()
    }

    pub fn save_index(&self, folder: &str, index: &Index) -> io::Result<()> {
        self.write(
            &self.dir(folder).join("index.json"),
            &serde_json::to_vec(index)?,
        )
    }

    pub fn message(&self, folder: &str, uid: u32) -> Option<Vec<u8>> {
        fs::read(self.dir(folder).join(format!("{uid}.eml"))).ok()
    }

    pub fn save_message(&self, folder: &str, uid: u32, raw: &[u8]) -> io::Result<()> {
        self.write(&self.dir(folder).join(format!("{uid}.eml")), raw)
    }

    pub fn remove_message(&self, folder: &str, uid: u32) {
        // Nothing to do if it was never cached.
        let _ = fs::remove_file(self.dir(folder).join(format!("{uid}.eml")));
    }

    /// Deletes everything cached for the account.
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.root) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn dir(&self, folder: &str) -> PathBuf {
        self.root.join(format!("{:08x}", folder_key(folder)))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&self.root, fs::Permissions::from_mode(0o700))?;
            }
        }
        // Write then rename, so a crash cannot leave half a file.
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, bytes)?;
        fs::rename(temporary, path)
    }
}

/// Bytes used by every account's cached mail.
pub fn total_size() -> u64 {
    fn size(path: &Path) -> u64 {
        let Ok(entries) = fs::read_dir(path) else {
            return 0;
        };
        entries
            .flatten()
            .map(|entry| match entry.metadata() {
                Ok(meta) if meta.is_dir() => size(&entry.path()),
                Ok(meta) => meta.len(),
                Err(_) => 0,
            })
            .sum()
    }
    data_dir().map_or(0, |dir| size(&dir.join("mail")))
}

fn read_json<T: for<'a> Deserialize<'a>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}
