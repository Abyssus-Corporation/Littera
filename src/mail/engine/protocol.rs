use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use crate::mail::{
    imap::{MailError, Mark},
    models::{Folder, Message, Role},
};

/// Where the worker gets the password from.
pub enum Credentials {
    /// Typed just now: saved to the keychain once the server accepts it.
    New(String),
    /// Already in the keychain.
    Stored,
}

pub enum Command {
    Refresh,
    /// The user is looking at this folder: sync it and keep it fresh.
    Open(Arc<str>),
    /// Forget what was downloaded and fetch it again.
    ClearCache,
    /// Fetch further back in a folder.
    Older(Arc<str>),
    Search {
        folder: Arc<str>,
        words: String,
    },
    /// Remove for good.
    Delete {
        folder: Arc<str>,
        uid: u32,
    },
    /// Move to a folder named by the server.
    MoveTo {
        folder: Arc<str>,
        uid: u32,
        destination: String,
    },
    Mark {
        folder: Arc<str>,
        uid: u32,
        mark: Mark,
    },
    /// Move to the folder playing `to`, creating it if the server has none.
    Move {
        folder: Arc<str>,
        uid: u32,
        to: Role,
    },
    /// Store a copy of a message in the folder playing `to`, creating it if needed.
    Append {
        to: Role,
        raw: Vec<u8>,
    },
    Stop,
}

/// Each worker has its own event channel, so events need no account id.
pub enum Event {
    Connected,
    Folders(Vec<Folder>),
    Messages {
        folder: Arc<str>,
        messages: Vec<Arc<Message>>,
    },
    Failed(MailError),
}

/// The UI's side of a worker. Dropping it stops the thread.
pub struct WorkerHandle {
    pub(super) commands: mpsc::Sender<Command>,
    pub(super) forget: Arc<AtomicBool>,
}

impl WorkerHandle {
    /// `false` when the worker has already stopped.
    pub fn send(&self, command: Command) -> bool {
        self.commands.send(command).is_ok()
    }

    /// The account is being removed: the worker deletes its cache as it stops, so
    /// nothing it was still downloading is left behind.
    pub fn forget(&self) {
        self.forget.store(true, Ordering::Relaxed);
    }
}

impl Drop for WorkerHandle {
    fn drop(&mut self) {
        self.send(Command::Stop);
    }
}
