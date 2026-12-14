//! Passwords in the OS keychain (macOS Keychain, Windows Credential Manager).
//! These calls may block on a system prompt: never call them from the UI thread.

use keyring::Entry;

use crate::mail::models::Account;

const SERVICE: &str = "Littera";

/// Windows caps a credential at 2560 bytes of UTF-16, less than some OAuth tokens, so
/// long secrets are spread over numbered entries.
const PART: usize = 1000;
const PARTS: &str = "littera-parts:";

fn entry(account: &Account, part: usize) -> Result<Entry, String> {
    let mut user = format!("{}@{}", account.email, account.imap.host);
    if part > 0 {
        user.push_str(&format!("#{part}"));
    }
    Entry::new(SERVICE, &user).map_err(|error| error.to_string())
}

fn write(account: &Account, part: usize, value: &str) -> Result<(), String> {
    entry(account, part)?
        .set_password(value)
        .map_err(|error| error.to_string())
}

fn read(account: &Account, part: usize) -> Result<String, String> {
    entry(account, part)?
        .get_password()
        .map_err(|error| error.to_string())
}

pub fn save(account: &Account, password: &str) -> Result<(), String> {
    let characters: Vec<char> = password.chars().collect();
    if characters.len() <= PART {
        return write(account, 0, password);
    }
    let parts: Vec<String> = characters
        .chunks(PART)
        .map(|part| part.iter().collect())
        .collect();
    for (number, part) in parts.iter().enumerate() {
        write(account, number + 1, part)?;
    }
    write(account, 0, &format!("{PARTS}{}", parts.len()))
}

fn part_count(value: &str) -> Option<usize> {
    value.strip_prefix(PARTS)?.parse().ok()
}

pub fn load(account: &Account) -> Result<String, String> {
    let value = read(account, 0)?;
    match part_count(&value) {
        Some(count) => (1..=count).map(|part| read(account, part)).collect(),
        None => Ok(value),
    }
}

/// Files the password under the account's new server.
pub fn moved(from: &Account, to: &Account) -> Result<(), String> {
    save(to, &load(from)?)?;
    delete(from)
}

pub fn delete(account: &Account) -> Result<(), String> {
    let count = read(account, 0).ok().and_then(|value| part_count(&value));
    for part in 1..=count.unwrap_or(0) {
        // Leftovers would be harmless.
        let _ = entry(account, part)?.delete_credential();
    }
    entry(account, 0)?
        .delete_credential()
        .map_err(|error| error.to_string())
}
