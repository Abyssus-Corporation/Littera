use std::sync::{Arc, mpsc};

use crate::mail::{imap::MailError, models::Message};

/// Where the worker gets the password from.
pub enum Credentials {
    /// Typed just now: saved to the keychain once the server accepts it.
    New(String),
    /// Already in the keychain.
    Stored,
}

pub enum Command {
    Refresh,
    MarkSeen(u32),
}

/// Each worker has its own event channel, so events need no account id.
pub enum Event {
    Connected,
    Inbox(Vec<Arc<Message>>),
    Failed(MailError),
}

/// The UI's side of a worker. Dropping it stops the thread.
pub struct WorkerHandle(pub(super) mpsc::Sender<Command>);

impl WorkerHandle {
    /// `false` when the worker has already stopped.
    pub fn send(&self, command: Command) -> bool {
        self.0.send(command).is_ok()
    }
}
