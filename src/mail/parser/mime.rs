use std::sync::Arc;

use mail_parser::{AddressList, MessageParser};

use crate::mail::models::{Address, Attachment, Message, MessageId};

const PREVIEW_CHARS: usize = 160;

/// Turns a raw RFC 5322 message into the model. Never fails: unreadable parts stay empty.
pub fn parse(id: MessageId, folder: Arc<str>, raw: &[u8]) -> Message {
    let parsed = MessageParser::default().parse(raw);
    let parsed = parsed.as_ref();

    let sender = parsed.and_then(|m| m.from()).and_then(|list| list.first());
    let sender_email = sender
        .as_ref()
        .and_then(|s| s.address())
        .unwrap_or_default()
        .to_string();
    let sender_name = sender
        .as_ref()
        .and_then(|s| s.name())
        .map_or_else(|| sender_email.clone(), str::to_string);

    let body = parsed
        .and_then(|m| m.body_text(0))
        .map(|text| text.replace("\r\n", "\n"))
        .unwrap_or_default();
    // `body_html` would synthesise HTML from plain text, so look for a real HTML part.
    let has_html = parsed.is_some_and(|m| {
        m.html_body().any(|part| {
            part.content_type()
                .and_then(|kind| kind.subtype().map(|s| s.eq_ignore_ascii_case("html")))
                .unwrap_or(false)
        })
    });
    let html = parsed
        .filter(|_| has_html)
        .and_then(|m| m.body_html(0))
        .map(|html| html.as_ref().into());

    let preview = body
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(PREVIEW_CHARS)
        .collect();

    Message {
        id,
        folder,
        sender_name,
        sender_email,
        subject: parsed
            .and_then(|m| m.subject())
            .unwrap_or_default()
            .to_string(),
        preview,
        body,
        html,
        received: parsed
            .and_then(|m| m.date())
            .map_or(0, |date| date.to_timestamp()),
        // Flags are not part of the message itself; the sync fills them in.
        unread: false,
        flagged: false,
        to: addresses(parsed.and_then(|m| m.to())),
        cc: addresses(parsed.and_then(|m| m.cc())),
        reply_to: addresses(parsed.and_then(|m| m.reply_to())),
        message_id: parsed.and_then(|m| m.message_id()).map(str::to_string),
        references: parsed
            .and_then(|m| m.references())
            .map_or_else(Vec::new, |ids| ids.iter().map(str::to_string).collect()),
        unsubscribe: parsed
            .and_then(|m| m.list_unsubscribe())
            .and_then(|list| {
                let targets: Vec<_> = list
                    .mailboxes()
                    .filter_map(|mailbox| mailbox.address().map(str::to_string))
                    .collect();
                ["https://", "mailto:"]
                    .iter()
                    .find_map(|scheme| targets.iter().find(|t| t.starts_with(scheme)).cloned())
            }),
        attachments: parsed.map_or_else(Vec::new, |m| {
            m.attachments()
                .enumerate()
                .map(|(index, part)| Attachment {
                    name: part
                        .attachment_name()
                        .map_or_else(|| format!("attachment-{}", index + 1), str::to_string),
                    size: part.decoded_len(),
                })
                .collect()
        }),
    }
}

/// The bytes of the attachment at `index`, counted as in [`Message::attachments`].
pub fn attachment(raw: &[u8], index: usize) -> Option<Vec<u8>> {
    let parsed = MessageParser::default().parse(raw)?;
    parsed
        .attachments()
        .nth(index)
        .map(|part| part.decoded().into_owned())
}

fn addresses(list: Option<AddressList>) -> Vec<Address> {
    list.into_iter()
        .flat_map(|list| list.mailboxes())
        .filter_map(|mailbox| {
            Some(Address {
                name: mailbox.name().map(str::to_string),
                email: mailbox.address()?.to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_web_unsubscribe_link_wins() {
        let raw = b"List-Unsubscribe: <mailto:off@x.com>, <https://x.com/off?u=1>\r\n\r\nhi";
        let id = MessageId {
            account: 1,
            folder: 1,
            uid: 1,
        };
        let message = parse(id, "INBOX".into(), raw);
        assert_eq!(message.unsubscribe.as_deref(), Some("https://x.com/off?u=1"));
    }
}
