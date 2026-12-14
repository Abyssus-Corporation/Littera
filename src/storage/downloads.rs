//! Saving attachments to the user's Downloads folder.

use std::{fs, io, path::PathBuf};

/// Writes without overwriting anything, and returns where.
pub fn save(name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let dir = directories::UserDirs::new()
        .and_then(|dirs| dirs.download_dir().map(PathBuf::from))
        .ok_or_else(|| io::Error::other("no Downloads folder"))?;
    fs::create_dir_all(&dir)?;
    let name = safe(name);
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (name.as_str(), String::new()),
    };
    for number in 0..1000 {
        let candidate = match number {
            0 => dir.join(&name),
            _ => dir.join(format!("{stem} ({number}){extension}")),
        };
        match fs::File::options()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                io::Write::write_all(&mut file, bytes)?;
                return Ok(candidate);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("too many files with this name"))
}

/// The sender chooses the name: keep it a plain file name on every system.
fn safe(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let cleaned = cleaned.trim_matches([' ', '.']).to_string();
    let device = cleaned.split('.').next().unwrap_or_default().to_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&device.as_str())
        || (device.len() == 4 && (device.starts_with("COM") || device.starts_with("LPT")));
    match (cleaned.is_empty(), reserved) {
        (true, _) => "attachment".into(),
        (_, true) => format!("_{cleaned}"),
        _ => cleaned,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_mail_cannot_escape_the_folder() {
        assert_eq!(safe("../../etc/passwd"), "_.._etc_passwd");
        assert_eq!(safe("con.txt"), "_con.txt");
        assert_eq!(safe(" .. "), "attachment");
        assert_eq!(safe("relatório.pdf"), "relatório.pdf");
    }
}
