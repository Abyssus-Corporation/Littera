//! Telling the user about new mail. Decides what to say; GPUI delivers it natively.

mod tracker;

use std::sync::Arc;

use gpui::SystemNotification;

pub use tracker::Tracker;

use crate::{
    i18n::t,
    mail::models::{Message, MessageId},
};

/// More arrivals than this at once become a single summary.
const SEPARATE: usize = 3;
const SUMMARY_TAG: &str = "mail";

/// What to post for `messages`, which arrived together. Without `preview` nothing
/// about the mail itself is shown.
pub fn compose(messages: &[Arc<Message>], preview: bool) -> Vec<SystemNotification> {
    let notification = |tag: String, title: String, body: String| SystemNotification {
        tag: tag.into(),
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    };
    if messages.is_empty() {
        Vec::new()
    } else if !preview || messages.len() > SEPARATE {
        vec![notification(
            SUMMARY_TAG.into(),
            "Littera".into(),
            (t().new_messages)(messages.len()),
        )]
    } else {
        messages
            .iter()
            .map(|message| {
                let subject = if message.subject.is_empty() {
                    t().no_subject.to_string()
                } else {
                    message.subject.clone()
                };
                notification(tag(message.id), message.sender_name.clone(), subject)
            })
            .collect()
    }
}

fn tag(id: MessageId) -> String {
    format!("{SUMMARY_TAG}:{}:{}:{}", id.account, id.folder, id.uid)
}

/// The message a clicked notification was about, if it was about one.
pub fn message_of(tag: &str) -> Option<MessageId> {
    let mut parts = tag.strip_prefix(SUMMARY_TAG)?.strip_prefix(':')?.split(':');
    Some(MessageId {
        account: parts.next()?.parse().ok()?,
        folder: parts.next()?.parse().ok()?,
        uid: parts.next()?.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_leads_back_to_its_message() {
        let id = MessageId {
            account: 2,
            folder: 77,
            uid: 9,
        };
        assert_eq!(message_of(&tag(id)), Some(id));
        assert_eq!(message_of(SUMMARY_TAG), None);
    }
}
