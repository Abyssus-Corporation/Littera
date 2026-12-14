pub mod account_switcher;
mod composer;
mod inbox;
mod message_menu;
mod outbox_toast;
mod mailbox_sidebar;
mod settings;
pub mod message_list;
pub mod onboarding;
pub mod reader;
mod root;

pub use inbox::Inbox;
pub use settings::{SettingsEvent, SettingsView};
pub use mailbox_sidebar::{MailboxSidebar, OpenHandler};
pub use message_list::MessageList;
pub use reader::Reader;
pub use root::RootView;
