//! Building and sending a message. Blocking: background threads only.

use lettre::{
    Message, SmtpTransport, Transport,
    message::{
        Attachment, Mailbox, MessageBuilder, MultiPart, SinglePart,
        header::{ContentType, InReplyTo, References},
    },
    transport::smtp::authentication::{Credentials, Mechanism},
};

use crate::{
    accounts::auth::Secret,
    compose::{self, Draft},
    mail::models::Account,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendError {
    NoRecipient,
    BadAddress(String),
    Server(String),
}

fn mailbox(entry: &str) -> Result<Mailbox, SendError> {
    entry
        .parse()
        .map_err(|_| SendError::BadAddress(entry.to_string()))
}

/// The message as it goes on the wire. Drafts may still lack recipients.
pub fn build(account: &Account, draft: &Draft, sending: bool) -> Result<Message, SendError> {
    let from = Mailbox::new(
        Some(account.name.clone()).filter(|name| !name.is_empty()),
        account
            .email
            .parse()
            .map_err(|_| SendError::BadAddress(account.email.clone()))?,
    );
    let mut builder: MessageBuilder = Message::builder()
        .from(from.clone())
        .subject(draft.subject.clone())
        .message_id(None);

    let mut recipients = 0;
    for (field, add) in [
        (&draft.to, MessageBuilder::to as fn(_, Mailbox) -> _),
        (&draft.cc, MessageBuilder::cc),
        (&draft.bcc, MessageBuilder::bcc),
    ] {
        for entry in compose::split(field) {
            builder = add(builder, mailbox(&entry)?);
            recipients += 1;
        }
    }
    if recipients == 0 {
        if sending {
            return Err(SendError::NoRecipient);
        }
        // The builder insists on an envelope.
        builder = builder.to(from);
    }
    // A draft must keep its blind recipients to be finished later.
    if !sending {
        builder = builder.keep_bcc();
    }
    if let Some(id) = &draft.in_reply_to {
        builder = builder.header(InReplyTo::from(format!("<{id}>")));
    }
    if !draft.references.is_empty() {
        let chain: Vec<String> = draft.references.iter().map(|id| format!("<{id}>")).collect();
        builder = builder.header(References::from(chain.join(" ")));
    }

    let text = SinglePart::plain(draft.body.clone());
    let built = if draft.attachments.is_empty() {
        builder.singlepart(text)
    } else {
        let mut parts = MultiPart::mixed().singlepart(text);
        for file in &draft.attachments {
            let kind = ContentType::parse(content_type(&file.name))
                .map_err(|error| SendError::Server(error.to_string()))?;
            parts = parts.singlepart(
                Attachment::new(file.name.clone()).body(file.bytes.clone(), kind),
            );
        }
        builder.multipart(parts)
    };
    built.map_err(|error| SendError::Server(error.to_string()))
}

pub fn send(account: &Account, secret: &Secret, message: &Message) -> Result<(), SendError> {
    let server = |error: lettre::transport::smtp::Error| SendError::Server(error.to_string());
    let settings = account.smtp();
    // Both forms require a verified certificate; there is no plaintext fallback.
    let builder = if settings.port == 465 {
        SmtpTransport::relay(&settings.host)
    } else {
        SmtpTransport::starttls_relay(&settings.host)
    }
    .map_err(server)?
    .port(settings.port);
    let builder = match secret {
        Secret::Password(password) => builder.credentials(Credentials::new(
            account.email.clone(),
            password.clone(),
        )),
        Secret::Token(token) => builder
            .credentials(Credentials::new(account.email.clone(), token.clone()))
            .authentication(vec![Mechanism::Xoauth2]),
    };
    builder.build().send(message).map_err(server)?;
    Ok(())
}

fn content_type(name: &str) -> &'static str {
    let extension = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match extension.as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "txt" | "md" => "text/plain",
        "html" => "text/html",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compose::OutgoingFile, mail::models::ImapSettings};

    fn account() -> Account {
        Account {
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
        }
    }

    #[test]
    fn a_reply_with_a_file_is_threaded_and_hides_blind_copies() {
        let draft = Draft {
            to: "ana@example.test".into(),
            bcc: "secret@example.test".into(),
            subject: "Re: Plans".into(),
            in_reply_to: Some("abc@example.test".into()),
            attachments: vec![OutgoingFile {
                name: "a.pdf".into(),
                bytes: b"x".to_vec(),
            }],
            ..Draft::default()
        };
        let message = build(&account(), &draft, true).unwrap();
        assert_eq!(message.envelope().to().len(), 2);
        let wire = String::from_utf8(message.formatted()).unwrap();
        assert!(wire.contains("In-Reply-To: <abc@example.test>"));
        assert!(wire.contains("application/pdf"));
        assert!(!wire.contains("secret@example.test"));
    }

    #[test]
    fn sending_needs_someone_but_a_draft_does_not() {
        let draft = Draft::default();
        assert_eq!(
            build(&account(), &draft, true).err(),
            Some(SendError::NoRecipient)
        );
        assert!(build(&account(), &draft, false).is_ok());
    }
}
