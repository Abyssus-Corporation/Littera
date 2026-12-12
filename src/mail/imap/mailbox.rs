use std::{
    collections::HashMap,
    io::{Read, Write},
    sync::Arc,
};

use imap::types::Flag;

use super::MailError;
use crate::mail::{
    models::{Message, MessageId},
    parser,
};

/// How many of the newest messages are kept.
const WINDOW: u32 = 50;

/// Incremental view of the newest messages of the inbox. Bodies are downloaded once.
pub struct InboxSync {
    account: u32,
    uid_validity: Option<u32>,
    known: HashMap<u32, Arc<Message>>,
}

impl InboxSync {
    pub fn new(account: u32) -> Self {
        Self {
            account,
            uid_validity: None,
            known: HashMap::new(),
        }
    }

    /// Returns the newest messages, most recent first.
    pub fn sync<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
    ) -> Result<Vec<Arc<Message>>, MailError> {
        let mailbox = session.select("INBOX")?;
        // UIDs are meaningless once the server changes their validity.
        if mailbox.uid_validity != self.uid_validity {
            self.uid_validity = mailbox.uid_validity;
            self.known.clear();
        }
        if mailbox.exists == 0 {
            self.known.clear();
            return Ok(Vec::new());
        }

        let first = mailbox.exists.saturating_sub(WINDOW - 1).max(1);
        let listing = session.fetch(format!("{first}:{}", mailbox.exists), "(UID FLAGS)")?;
        let unread: HashMap<u32, bool> = listing
            .iter()
            .filter_map(|fetch| Some((fetch.uid?, !fetch.flags().contains(&Flag::Seen))))
            .collect();

        self.known.retain(|uid, _| unread.contains_key(uid));
        let missing: Vec<String> = unread
            .keys()
            .filter(|uid| !self.known.contains_key(uid))
            .map(u32::to_string)
            .collect();

        if !missing.is_empty() {
            // PEEK: downloading must not mark anything as read.
            let fetched = session.uid_fetch(missing.join(","), "(UID BODY.PEEK[])")?;
            for fetch in fetched.iter() {
                let (Some(uid), Some(raw)) = (fetch.uid, fetch.body()) else {
                    continue;
                };
                let id = MessageId {
                    account: self.account,
                    uid,
                };
                let unread = unread.get(&uid).copied().unwrap_or(false);
                self.known.insert(uid, Arc::new(parser::parse(id, raw, unread)));
            }
        }

        for (uid, message) in &mut self.known {
            if let Some(&unread) = unread.get(uid)
                && message.unread != unread
            {
                Arc::make_mut(message).unread = unread;
            }
        }

        let mut messages: Vec<_> = self.known.values().cloned().collect();
        messages.sort_by_key(|m| std::cmp::Reverse((m.received, m.id.uid)));
        Ok(messages)
    }

    /// Flags a message as read on the server.
    pub fn mark_seen<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
        uid: u32,
    ) -> Result<(), MailError> {
        session.select("INBOX")?;
        session.uid_store(uid.to_string(), "+FLAGS.SILENT (\\Seen)")?;
        if let Some(message) = self.known.get_mut(&uid) {
            Arc::make_mut(message).unread = false;
        }
        Ok(())
    }
}
