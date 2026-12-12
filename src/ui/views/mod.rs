pub mod account_switcher;
mod inbox;
pub mod onboarding;
mod mailbox_sidebar;
pub mod message_list;
pub mod reader;
mod root;

pub use inbox::Inbox;
pub use mailbox_sidebar::MailboxSidebar;
pub use message_list::MessageList;
pub use reader::Reader;
pub use root::RootView;
