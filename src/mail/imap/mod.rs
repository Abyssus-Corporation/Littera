//! Blocking IMAP. Only the engine's worker threads may call into this module.

mod connection;
mod error;
mod folders;
mod sync;

pub use connection::{ImapSession, connect};
pub use error::MailError;
pub use folders::list as list_folders;
pub use ::imap::types::Flag;
pub use sync::{FolderSync, Mark};

#[cfg(test)]
mod tests;
