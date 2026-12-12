use std::sync::Arc;

/// Unique across accounts and folders: IMAP UIDs are only unique within one folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MessageId {
    pub account: u32,
    /// [`folder_key`](super::folder_key) of the folder.
    pub folder: u32,
    pub uid: u32,
}

/// A mail message as the UI needs it. Plain data: no UI or protocol types.
#[derive(Clone, Debug)]
pub struct Message {
    pub id: MessageId,
    /// Server name of the folder holding it.
    pub folder: Arc<str>,
    pub sender_name: String,
    pub sender_email: String,
    pub subject: String,
    pub preview: String,
    pub body: String,
    /// HTML version of the body, preferred over `body` when present.
    pub html: Option<Arc<str>>,
    /// Unix time, in seconds.
    pub received: i64,
    pub unread: bool,
    /// Starred.
    pub flagged: bool,
}
