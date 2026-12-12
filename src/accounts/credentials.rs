//! Passwords in the OS keychain (macOS Keychain, Windows Credential Manager).
//! These calls may block on a system prompt: never call them from the UI thread.

use keyring::Entry;

use crate::mail::models::Account;

const SERVICE: &str = "Littera";

fn entry(account: &Account) -> Result<Entry, String> {
    let user = format!("{}@{}", account.email, account.imap.host);
    Entry::new(SERVICE, &user).map_err(|error| error.to_string())
}

pub fn save(account: &Account, password: &str) -> Result<(), String> {
    entry(account)?
        .set_password(password)
        .map_err(|error| error.to_string())
}

pub fn load(account: &Account) -> Result<String, String> {
    entry(account)?
        .get_password()
        .map_err(|error| error.to_string())
}

pub fn delete(account: &Account) -> Result<(), String> {
    entry(account)?
        .delete_credential()
        .map_err(|error| error.to_string())
}
