//! Blocking IMAP. Only the engine's worker threads may call into this module.

mod connection;
mod error;
mod mailbox;

pub use connection::{ImapSession, connect};
pub use error::MailError;
pub use mailbox::InboxSync;

#[cfg(test)]
mod tests;
