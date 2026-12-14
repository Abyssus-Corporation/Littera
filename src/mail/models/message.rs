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
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub reply_to: Vec<Address>,
    /// `Message-ID` header, and the chain it replies to, without angle brackets.
    pub message_id: Option<String>,
    pub references: Vec<String>,
    pub attachments: Vec<Attachment>,
    /// Where `List-Unsubscribe` says to go: an `https:` or `mailto:` address.
    pub unsubscribe: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}

/// A file carried by a message. The bytes stay in the cached source.
#[derive(Clone, Debug)]
pub struct Attachment {
    pub name: String,
    pub size: usize,
}
