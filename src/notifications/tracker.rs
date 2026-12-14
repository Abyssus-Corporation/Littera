//! Remembers the newest message seen per inbox, so only arrivals are announced,
//! including the ones that came in while the app was not running.

use std::{collections::HashMap, fs, path::PathBuf, sync::Arc};

use crate::{
    config::paths::data_dir,
    mail::models::{Account, Message},
};

#[derive(Default)]
pub struct Tracker {
    /// Highest UID seen, by account address and server.
    newest: HashMap<String, u32>,
    path: Option<PathBuf>,
}

fn key(account: &Account) -> String {
    format!("{}@{}", account.email, account.imap.host)
}

impl Tracker {
    pub fn load() -> Self {
        let path = data_dir().map(|dir| dir.join("seen.json"));
        let newest = path
            .as_ref()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { newest, path }
    }

    /// The unread messages of `inbox` that were not there before. The first look at
    /// an account announces nothing.
    pub fn arrivals(&mut self, account: &Account, inbox: &[Arc<Message>]) -> Vec<Arc<Message>> {
        let Some(newest) = inbox.iter().map(|m| m.id.uid).max() else {
            return Vec::new();
        };
        let before = self.newest.insert(key(account), newest);
        if before != Some(newest) {
            self.save();
        }
        let Some(before) = before else {
            return Vec::new();
        };
        inbox
            .iter()
            .filter(|m| m.unread && m.id.uid > before)
            .cloned()
            .collect()
    }

    pub fn forget(&mut self, account: &Account) {
        if self.newest.remove(&key(account)).is_some() {
            self.save();
        }
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(path, serde_json::to_vec(&self.newest)?));
        if let Err(error) = written {
            eprintln!("could not remember which mail was seen: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::models::{ImapSettings, MessageId};

    fn message(uid: u32, unread: bool) -> Arc<Message> {
        let id = MessageId {
            account: 1,
            folder: 0,
            uid,
        };
        Arc::new(Message {
            id,
            folder: "INBOX".into(),
            sender_name: String::new(),
            sender_email: String::new(),
            subject: String::new(),
            preview: String::new(),
            body: String::new(),
            html: None,
            received: 0,
            unread,
            flagged: false,
            to: Vec::new(),
            cc: Vec::new(),
            reply_to: Vec::new(),
            message_id: None,
            references: Vec::new(),
            attachments: Vec::new(),
            unsubscribe: None,
        })
    }

    #[test]
    fn only_unread_arrivals_are_announced() {
        let account = Account {
            id: 1,
            name: "Me".into(),
            email: "me@example.test".into(),
            imap: ImapSettings {
                host: "imap.example.test".into(),
                port: 993,
            },
            smtp: None,
            auth: Default::default(),
            signature: String::new(),
        };
        let mut tracker = Tracker::default();
        let mut uids = |inbox: &[Arc<Message>]| -> Vec<u32> {
            let found = tracker.arrivals(&account, inbox);
            found.iter().map(|m| m.id.uid).collect()
        };

        assert!(uids(&[message(5, true)]).is_empty(), "first look");
        assert!(uids(&[message(5, true)]).is_empty(), "nothing new");
        assert_eq!(
            uids(&[message(7, true), message(6, false), message(5, true)]),
            [7]
        );
        // The newest one was moved away.
        assert!(uids(&[message(5, true)]).is_empty());
    }
}
