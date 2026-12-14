mod account;
mod folder;
mod message;

pub use account::{Account, AccountScope, AuthKind, ImapSettings, SmtpSettings};
pub use folder::{Folder, Role, folder_key};
pub use message::{Address, Attachment, Message, MessageId};
