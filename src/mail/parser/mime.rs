use std::sync::Arc;

use mail_parser::MessageParser;

use crate::mail::models::{Message, MessageId};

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
    }
}
