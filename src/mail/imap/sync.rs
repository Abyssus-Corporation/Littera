//! Keeping the newest messages of one folder, and changing them on the server.

use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
    sync::Arc,
};

use imap::types::Flag;

use super::MailError;
use crate::{
    mail::{
        models::{Message, MessageId, folder_key},
        parser,
    },
    storage::cache::{Cache, Flags, Index},
};

/// How many of the newest messages are kept per folder.
const WINDOW: u32 = 50;

/// A flag the user can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Read(bool),
    Starred(bool),
}

/// Incremental view of a folder. Bodies are downloaded once and cached.
pub struct FolderSync {
    account: u32,
    name: Arc<str>,
    uid_validity: Option<u32>,
    known: HashMap<u32, Arc<Message>>,
    cache: Option<Cache>,
    /// How many of the newest to keep; grows when older mail is asked for.
    window: u32,
    /// Found by searching: kept although older than the window.
    found: HashSet<u32>,
}

impl FolderSync {
    /// Starts from whatever the cache holds.
    pub fn new(account: u32, name: &str, cache: Option<Cache>) -> Self {
        let mut folder = Self {
            account,
            name: name.into(),
            uid_validity: None,
            known: HashMap::new(),
            cache,
            window: WINDOW,
            found: HashSet::new(),
        };
        if let Some(cache) = folder.cache.clone() {
            let index = cache.index(name);
            folder.uid_validity = index.uid_validity;
            for (uid, flags) in index.flags {
                if let Some(raw) = cache.message(name, uid) {
                    folder.insert(uid, &raw, flags);
                }
            }
        }
        folder
    }

    /// Newest first.
    pub fn messages(&self) -> Vec<Arc<Message>> {
        let mut messages: Vec<_> = self.known.values().cloned().collect();
        messages.sort_by_key(|m| std::cmp::Reverse((m.received, m.id.uid)));
        messages
    }

    pub fn sync<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
    ) -> Result<(), MailError> {
        let mailbox = session.select(&*self.name)?;
        // UIDs are meaningless once the server changes their validity.
        if mailbox.uid_validity != self.uid_validity {
            self.uid_validity = mailbox.uid_validity;
            for uid in std::mem::take(&mut self.known).into_keys() {
                self.uncache(uid);
            }
        }

        let mut listed = HashMap::new();
        if mailbox.exists > 0 {
            let first = mailbox.exists.saturating_sub(self.window - 1).max(1);
            let listing = session.fetch(format!("{first}:{}", mailbox.exists), "(UID FLAGS)")?;
            for fetch in listing.iter() {
                if let Some(uid) = fetch.uid {
                    let flags = Flags {
                        unread: !fetch.flags().contains(&Flag::Seen),
                        flagged: fetch.flags().contains(&Flag::Flagged),
                    };
                    listed.insert(uid, flags);
                }
            }
        }

        // Older finds stay only while the server still has them.
        let older: Vec<String> = self
            .found
            .iter()
            .filter(|uid| !listed.contains_key(uid))
            .map(u32::to_string)
            .collect();
        if !older.is_empty() {
            let listing = session.uid_fetch(older.join(","), "(UID FLAGS)")?;
            for fetch in listing.iter() {
                if let Some(uid) = fetch.uid {
                    let flags = Flags {
                        unread: !fetch.flags().contains(&Flag::Seen),
                        flagged: fetch.flags().contains(&Flag::Flagged),
                    };
                    listed.insert(uid, flags);
                }
            }
        }

        let gone: Vec<u32> = self
            .known
            .keys()
            .filter(|uid| !listed.contains_key(uid))
            .copied()
            .collect();
        for uid in gone {
            self.known.remove(&uid);
            self.uncache(uid);
        }

        let missing: Vec<String> = listed
            .keys()
            .filter(|uid| !self.known.contains_key(uid))
            .map(u32::to_string)
            .collect();
        if !missing.is_empty() {
            self.download(session, &missing)?;
        }

        for (uid, message) in &mut self.known {
            if let Some(flags) = listed.get(uid)
                && (message.unread, message.flagged) != (flags.unread, flags.flagged)
            {
                let message = Arc::make_mut(message);
                (message.unread, message.flagged) = (flags.unread, flags.flagged);
            }
        }
        self.save_index();
        Ok(())
    }

    fn download<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
        uids: &[String],
    ) -> Result<(), MailError> {
        // PEEK: downloading must not mark anything as read.
        let fetched = session.uid_fetch(uids.join(","), "(UID BODY.PEEK[])")?;
        for fetch in fetched.iter() {
            let (Some(uid), Some(raw)) = (fetch.uid, fetch.body()) else {
                continue;
            };
            if let Some(cache) = &self.cache
                && let Err(error) = cache.save_message(&self.name, uid, raw)
            {
                eprintln!("could not cache a message: {error}");
            }
            self.insert(uid, raw, Flags::default());
        }
        Ok(())
    }

    /// Reaches further back on the next sync.
    pub fn older(&mut self) {
        self.window = self.window.saturating_add(WINDOW);
    }

    /// Asks the server for messages mentioning `words`, including ones not loaded.
    pub fn search<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
        words: &str,
    ) -> Result<(), MailError> {
        // A quoted IMAP string cannot hold line breaks; escape the two specials.
        let words: String = words
            .chars()
            .filter(|c| !c.is_control())
            .collect::<String>()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        session.select(&*self.name)?;
        let mut uids: Vec<u32> = session
            .uid_search(format!("CHARSET UTF-8 TEXT \"{words}\""))?
            .into_iter()
            .collect();
        uids.sort_unstable_by(|a, b| b.cmp(a));
        uids.truncate(WINDOW as usize);
        let missing: Vec<String> = uids
            .iter()
            .filter(|uid| !self.known.contains_key(uid))
            .map(u32::to_string)
            .collect();
        self.found.extend(uids);
        if !missing.is_empty() {
            self.download(session, &missing)?;
        }
        // The next sync fills in the flags of what was just downloaded.
        self.sync(session)
    }

    /// Removes one message for good. Only offered inside the Trash.
    pub fn delete<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
        uid: u32,
    ) -> Result<(), MailError> {
        // Without UIDPLUS, expunging would take everything marked by any client.
        if !session.capabilities()?.has_str("UIDPLUS") {
            return Err(MailError::Protocol(
                "the server cannot delete a single message".into(),
            ));
        }
        session.select(&*self.name)?;
        let uid_set = uid.to_string();
        session.uid_store(&uid_set, "+FLAGS.SILENT (\\Deleted)")?;
        session.uid_expunge(&uid_set)?;
        self.known.remove(&uid);
        self.found.remove(&uid);
        self.uncache(uid);
        self.save_index();
        Ok(())
    }

    pub fn mark<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
        uid: u32,
        mark: Mark,
    ) -> Result<(), MailError> {
        let (flag, set) = match mark {
            Mark::Read(read) => ("\\Seen", read),
            Mark::Starred(starred) => ("\\Flagged", starred),
        };
        let sign = if set { '+' } else { '-' };
        session.select(&*self.name)?;
        session.uid_store(uid.to_string(), format!("{sign}FLAGS.SILENT ({flag})"))?;
        if let Some(message) = self.known.get_mut(&uid) {
            let message = Arc::make_mut(message);
            match mark {
                Mark::Read(read) => message.unread = !read,
                Mark::Starred(starred) => message.flagged = starred,
            }
            self.save_index();
        }
        Ok(())
    }

    /// Moves a message to another folder, without ever expunging anything else.
    pub fn move_to<T: Read + Write>(
        &mut self,
        session: &mut imap::Session<T>,
        uid: u32,
        destination: &str,
    ) -> Result<(), MailError> {
        let capabilities = session.capabilities()?;
        let (can_move, can_expunge_one) = (
            capabilities.has_str("MOVE"),
            capabilities.has_str("UIDPLUS"),
        );
        session.select(&*self.name)?;
        let uid_set = uid.to_string();
        if can_move {
            session.uid_mv(&uid_set, destination)?;
        } else if can_expunge_one {
            session.uid_copy(&uid_set, destination)?;
            session.uid_store(&uid_set, "+FLAGS.SILENT (\\Deleted)")?;
            session.uid_expunge(&uid_set)?;
        } else {
            return Err(MailError::Protocol(
                "the server cannot move messages".into(),
            ));
        }
        self.known.remove(&uid);
        self.uncache(uid);
        self.save_index();
        Ok(())
    }

    fn insert(&mut self, uid: u32, raw: &[u8], flags: Flags) {
        let id = MessageId {
            account: self.account,
            folder: folder_key(&self.name),
            uid,
        };
        let mut message = parser::parse(id, self.name.clone(), raw);
        (message.unread, message.flagged) = (flags.unread, flags.flagged);
        self.known.insert(uid, Arc::new(message));
    }

    fn uncache(&self, uid: u32) {
        if let Some(cache) = &self.cache {
            cache.remove_message(&self.name, uid);
        }
    }

    fn save_index(&self) {
        let Some(cache) = &self.cache else { return };
        let index = Index {
            uid_validity: self.uid_validity,
            flags: self
                .known
                .iter()
                .map(|(uid, m)| {
                    let flags = Flags {
                        unread: m.unread,
                        flagged: m.flagged,
                    };
                    (*uid, flags)
                })
                .collect(),
        };
        if let Err(error) = cache.save_index(&self.name, &index) {
            eprintln!("could not update the mail cache: {error}");
        }
    }
}
