//! Matching messages against what was typed: every word has to be found, and
//! operators narrow it down (`from:`, `to:`, `subject:`, `is:`, `has:`).

use crate::mail::models::Message;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Query {
    terms: Vec<Term>,
}

#[derive(Debug, PartialEq, Eq)]
struct Term {
    negated: bool,
    test: Test,
}

#[derive(Debug, PartialEq, Eq)]
enum Test {
    Anywhere(String),
    From(String),
    To(String),
    Subject(String),
    Unread,
    Read,
    Starred,
    Attachment,
}

impl Query {
    pub fn parse(text: &str) -> Self {
        let terms = words(text)
            .into_iter()
            .filter_map(|word| {
                let (negated, word) = match word.strip_prefix('-') {
                    Some(rest) if !rest.is_empty() => (true, rest.to_string()),
                    _ => (false, word),
                };
                let lower = fold(&word);
                let test = match lower.split_once(':') {
                    // An operator still being typed matches everything.
                    Some(("from" | "to" | "subject" | "is" | "has", "")) => return None,
                    Some(("from", v)) => Test::From(v.to_string()),
                    Some(("to", v)) => Test::To(v.to_string()),
                    Some(("subject", v)) => Test::Subject(v.to_string()),
                    Some(("is", "unread")) => Test::Unread,
                    Some(("is", "read")) => Test::Read,
                    Some(("is", "starred")) => Test::Starred,
                    Some(("has", "attachment")) => Test::Attachment,
                    _ => Test::Anywhere(lower),
                };
                Some(Term { negated, test })
            })
            .collect();
        Self { terms }
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// The plain words, for asking the server.
    pub fn server_words(text: &str) -> String {
        words(text)
            .into_iter()
            .filter(|word| !word.starts_with('-') && !word.contains(':'))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn matches(&self, message: &Message) -> bool {
        let has = |text: &str, needle: &str| fold(text).contains(needle);
        let sender = |needle: &str| {
            has(&message.sender_name, needle) || has(&message.sender_email, needle)
        };
        let recipient = |needle: &str| {
            message.to.iter().chain(&message.cc).any(|a| {
                has(&a.email, needle) || a.name.as_deref().is_some_and(|n| has(n, needle))
            })
        };
        self.terms.iter().all(|term| {
            let found = match &term.test {
                Test::Anywhere(word) => {
                    sender(word)
                        || recipient(word)
                        || has(&message.subject, word)
                        || has(&message.body, word)
                        || message.attachments.iter().any(|a| has(&a.name, word))
                }
                Test::From(word) => sender(word),
                Test::To(word) => recipient(word),
                Test::Subject(word) => has(&message.subject, word),
                Test::Unread => message.unread,
                Test::Read => !message.unread,
                Test::Starred => message.flagged,
                Test::Attachment => !message.attachments.is_empty(),
            };
            found != term.negated
        })
    }
}

/// Lowercase without the accents, so "relatorio" finds "Relatório".
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Splits on spaces, keeping quoted phrases together.
fn words(text: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => words.push(String::new()),
            c => {
                if let Some(word) = words.last_mut() {
                    word.push(c);
                }
            }
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::{models::MessageId, parser};

    #[test]
    fn words_operators_accents_and_negation() {
        let raw = b"From: Ana <ana@example.test>\r\nTo: me@example.test\r\n\
            Subject: =?utf-8?q?Relat=C3=B3rio?=\r\n\r\nNumbers for March\r\n";
        let id = MessageId {
            account: 1,
            folder: 1,
            uid: 1,
        };
        let mut message = parser::parse(id, "INBOX".into(), raw);
        message.unread = true;
        let finds = |text: &str| Query::parse(text).matches(&message);

        assert!(finds("relatorio march"));
        assert!(finds("from:ana is:unread"));
        assert!(finds("\"numbers for\" to:me@"));
        assert!(finds("from:"));
        assert!(!finds("relatorio april"));
        assert!(!finds("-from:ana"));
        assert!(!finds("has:attachment"));
        assert_eq!(Query::server_words("from:ana march -x report"), "march report");
    }
}
