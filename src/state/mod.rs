//! Application state shared by the views: accounts, inboxes and the workers behind them.

mod mail_state;

pub use mail_state::{InboxStatus, LoginStatus, MailState, NewAccount, SignedIn, View};
