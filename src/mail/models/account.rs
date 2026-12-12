use serde::{Deserialize, Serialize};

/// A mail account. Holds no secrets: the password lives in the OS keychain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub imap: ImapSettings,
}

/// Where to read mail from. The connection is always TLS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImapSettings {
    pub host: String,
    pub port: u16,
}

impl ImapSettings {
    pub const DEFAULT_PORT: u16 = 993;

}

/// Which accounts the interface is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountScope {
    All,
    Account(u32),
}

impl AccountScope {
    pub fn includes(self, account: u32) -> bool {
        match self {
            Self::All => true,
            Self::Account(id) => id == account,
        }
    }
}
