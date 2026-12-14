//! Turning what is in the keychain into what the servers accept.

use super::oauth;
use crate::{
    config::oauth_apps,
    mail::models::{Account, AuthKind},
};

/// How to prove who one is, to IMAP and SMTP alike.
pub enum Secret {
    Password(String),
    /// A short-lived OAuth access token.
    Token(String),
}

/// `stored` is the password, or the refresh token of an OAuth account. May use the
/// network.
pub fn secret(account: &Account, stored: &str) -> Result<Secret, String> {
    Ok(match account.auth {
        AuthKind::Password => Secret::Password(stored.to_string()),
        kind => Secret::Token(oauth::access_token(kind, &oauth_apps::load(), stored)?),
    })
}
