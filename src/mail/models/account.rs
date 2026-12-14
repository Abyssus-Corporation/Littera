use serde::{Deserialize, Serialize};

/// A mail account. Holds no secrets: the password lives in the OS keychain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub imap: ImapSettings,
    #[serde(default)]
    pub auth: AuthKind,
    /// Where to send through; worked out from the IMAP server until set.
    #[serde(default)]
    pub smtp: Option<SmtpSettings>,
    /// Added below new messages.
    #[serde(default)]
    pub signature: String,
}

/// Where to send mail. Port 465 is TLS from the start; anything else must upgrade
/// with STARTTLS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmtpSettings {
    pub host: String,
    pub port: u16,
}

impl Account {
    pub fn smtp(&self) -> SmtpSettings {
        self.smtp.clone().unwrap_or_else(|| {
            let imap = self.imap.host.as_str();
            let (host, port) = match imap {
                "outlook.office365.com" => ("smtp.office365.com".to_string(), 587),
                "imap.mail.me.com" => ("smtp.mail.me.com".to_string(), 587),
                _ => match imap.strip_prefix("imap.") {
                    Some(domain) => (format!("smtp.{domain}"), 465),
                    None => (imap.to_string(), 465),
                },
            };
            SmtpSettings { host, port }
        })
    }
}

/// How the account signs in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthKind {
    #[default]
    Password,
    Google,
    Microsoft,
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
