//! Background mail work. The UI sends [`Command`]s and receives [`Event`]s; it never blocks.

mod protocol;
mod watcher;
mod worker;

pub use crate::mail::imap::{MailError, Mark};
pub use protocol::{Command, Credentials, Event, WorkerHandle};
pub use worker::spawn;
