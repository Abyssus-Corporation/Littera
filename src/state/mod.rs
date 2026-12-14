//! Application state shared by the views: accounts, inboxes and the workers behind them.

mod mail_state;
mod outbox;
mod preferences;
mod updater;

pub use outbox::Outbox;
pub use preferences::Preferences;
pub use updater::{UpdateStatus, Updater};
pub use mail_state::{InboxStatus, LoginStatus, MailState, NewAccount, NewMail, SignedIn, View};
