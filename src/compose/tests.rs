use super::*;
use crate::mail::{models::MessageId, parser};

const WORDS: Quoting = Quoting {
    wrote: |date, who| format!("On {date}, {who} wrote:"),
    forwarded: "--- Forwarded ---",
    from: "From:",
    date: "Date:",
    subject: "Subject:",
    to: "To:",
};

fn message() -> Message {
    let raw = b"From: \"Silva, Ana\" <ana@example.test>\r\n\
        To: me@example.test, Bo <bo@example.test>\r\n\
        Cc: cy@example.test\r\n\
        Subject: Plans\r\n\
        Message-ID: <abc@example.test>\r\n\r\nFirst line\r\n> older\r\n";
    let id = MessageId {
        account: 1,
        folder: 1,
        uid: 1,
    };
    parser::parse(id, "INBOX".into(), raw)
}

#[test]
fn reply_all_leaves_oneself_out_and_keeps_the_thread() {
    let draft = Draft::answering(
        Kind::ReplyAll,
        &message(),
        "ME@example.test",
        "Me",
        "Monday",
        &WORDS,
    );
    assert_eq!(
        split(&draft.to),
        ["\"Silva, Ana\" <ana@example.test>", "Bo <bo@example.test>"]
    );
    assert_eq!(draft.cc, "cy@example.test");
    assert_eq!(draft.subject, "Re: Plans");
    assert_eq!(draft.in_reply_to.as_deref(), Some("abc@example.test"));
    assert!(draft.body.starts_with("\n\n-- \nMe\n\nOn Monday,"));
    assert!(draft.body.contains("> First line\n>> older\n"));
}

#[test]
fn prefixes_are_not_stacked() {
    assert_eq!(prefixed("Re:", "RE: hello"), "RE: hello");
    assert_eq!(prefixed("Fwd:", "é"), "Fwd: é");
}
