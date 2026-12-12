pub mod account_switcher;
mod inbox;
mod mailbox_sidebar;
mod settings_panel;
pub mod message_list;
pub mod onboarding;
pub mod reader;
mod root;

pub use inbox::Inbox;
pub use settings_panel::SettingsPanel;
pub use mailbox_sidebar::{MailboxSidebar, OpenHandler};
pub use message_list::MessageList;
pub use reader::Reader;
pub use root::RootView;
