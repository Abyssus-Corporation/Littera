/// What a folder is for, when the server or its name says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Inbox,
    Sent,
    Drafts,
    Archive,
    Trash,
    Junk,
}

/// A mailbox on the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    /// Name as the server spells it; used in protocol commands.
    pub name: String,
    /// Name to show.
    pub label: String,
    pub role: Option<Role>,
}

/// Short stable key for a folder name (FNV-1a), for message ids and cache paths.
pub fn folder_key(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}
