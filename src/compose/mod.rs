//! A message being written: how replies and forwards start, and who they go to.

use serde::{Deserialize, Serialize};

use crate::mail::models::{Address, Message};

/// What the composer holds. Recipients are as typed, comma separated.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub account: u32,
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub subject: String,
    pub body: String,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    pub attachments: Vec<OutgoingFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OutgoingFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Reply,
    ReplyAll,
    Forward,
}

/// The words replies and forwards put around the original.
pub struct Quoting {
    pub wrote: fn(&str, &str) -> String,
    pub forwarded: &'static str,
    pub from: &'static str,
    pub date: &'static str,
    pub subject: &'static str,
    pub to: &'static str,
}

impl Draft {
    pub fn new(account: u32, signature: &str) -> Self {
        Self {
            account,
            body: signed(signature),
            ..Self::default()
        }
    }

    /// Starts a reply or forward of `message`, written by the owner of `own`.
    pub fn answering(
        kind: Kind,
        message: &Message,
        own: &str,
        signature: &str,
        date: &str,
        words: &Quoting,
    ) -> Self {
        let mut draft = Self::new(message.id.account, signature);
        let sender = Address {
            name: Some(message.sender_name.clone()).filter(|name| *name != message.sender_email),
            email: message.sender_email.clone(),
        };
        if kind == Kind::Forward {
            draft.subject = prefixed("Fwd:", &message.subject);
            draft.body.push_str(&format!(
                "\n\n{}\n{} {}\n{} {}\n{} {}\n{} {}\n\n{}",
                words.forwarded,
                words.from,
                join(std::slice::from_ref(&sender)),
                words.date,
                date,
                words.subject,
                message.subject,
                words.to,
                join(&message.to),
                message.body,
            ));
            return draft;
        }

        draft.subject = prefixed("Re:", &message.subject);
        let is_own = |address: &Address| address.email.eq_ignore_ascii_case(own);
        // Replying to one's own sent message goes to the same people again.
        let mut to = if is_own(&sender) {
            message.to.clone()
        } else if message.reply_to.is_empty() {
            vec![sender.clone()]
        } else {
            message.reply_to.clone()
        };
        let mut cc = Vec::new();
        if kind == Kind::ReplyAll {
            let known = |list: &[Address], address: &Address| {
                list.iter()
                    .any(|a| a.email.eq_ignore_ascii_case(&address.email))
            };
            for address in &message.to {
                if !is_own(address) && !known(&to, address) {
                    to.push(address.clone());
                }
            }
            for address in &message.cc {
                if !is_own(address) && !known(&to, address) {
                    cc.push(address.clone());
                }
            }
        }
        draft.to = join(&to);
        draft.cc = join(&cc);

        let quoted: String = message
            .body
            .trim_end()
            .lines()
            .map(|line| {
                if line.starts_with('>') {
                    format!(">{line}\n")
                } else {
                    format!("> {line}\n")
                }
            })
            .collect();
        draft.body.push_str(&format!(
            "\n\n{}\n{quoted}",
            (words.wrote)(date, &join(std::slice::from_ref(&sender)))
        ));
        draft.in_reply_to = message.message_id.clone();
        draft.references = message.references.clone();
        draft.references.extend(message.message_id.clone());
        draft
    }
}

fn signed(signature: &str) -> String {
    if signature.trim().is_empty() {
        String::new()
    } else {
        format!("\n\n-- \n{}", signature.trim_end())
    }
}

/// Adds "Re:" or "Fwd:" unless it is already there.
fn prefixed(prefix: &str, subject: &str) -> String {
    let already = subject
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix));
    if already {
        subject.to_string()
    } else {
        format!("{prefix} {subject}")
    }
}

/// `Name <email>` entries, comma separated.
pub fn join(addresses: &[Address]) -> String {
    addresses
        .iter()
        .map(|address| match &address.name {
            // A comma or bracket in the name would split the entry.
            Some(name) if name.contains([',', '<', '>', '"']) => {
                format!("\"{}\" <{}>", name.replace('"', "'"), address.email)
            }
            Some(name) => format!("{name} <{}>", address.email),
            None => address.email.clone(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Splits a recipient field on commas and semicolons outside quotes.
pub fn split(field: &str) -> Vec<String> {
    let mut entries = vec![String::new()];
    let mut quoted = false;
    for c in field.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' | ';' if !quoted => {
                entries.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(entry) = entries.last_mut() {
            entry.push(c);
        }
    }
    entries
        .into_iter()
        .map(|entry| entry.trim().to_string())
        .filter(|entry| !entry.is_empty())
        .collect()
}

pub mod recipients;
#[cfg(test)]
mod tests;
