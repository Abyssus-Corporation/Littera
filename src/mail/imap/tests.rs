//! Runs the real protocol code against a scripted server on localhost.
//! Plain TCP is only used here; `connect` always requires TLS.

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    thread,
};

use super::{FolderSync, MailError, Mark, connection::login, folders};
use crate::storage::cache::Cache;

const RAW: &str = "From: Ana Souza <ana@example.test>\r\n\
Subject: =?utf-8?q?Reuni=C3=A3o?=\r\n\
Date: Sat, 12 Dec 2026 09:41:00 +0000\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>Ol\u{e1}, tudo <b>certo</b>?</p>";

fn serve(mut stream: TcpStream) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
    stream.write_all(b"* OK ready\r\n").unwrap();

    while let Some(Ok(line)) = lines.next() {
        let (tag, command) = line.split_once(' ').unwrap();
        let reply = if command.starts_with("LOGIN") {
            if command.contains("wrong") {
                format!("{tag} NO [AUTHENTICATIONFAILED] bad credentials\r\n")
            } else {
                format!("{tag} OK logged in\r\n")
            }
        } else if command.starts_with("LIST") {
            format!(
                "* LIST (\\HasNoChildren) \"/\" INBOX\r\n\
                 * LIST (\\HasNoChildren \\Trash) \"/\" \"Deleted\"\r\n\
                 * LIST (\\Noselect) \"/\" \"Parent\"\r\n\
                 * LIST (\\HasNoChildren) \"/\" \"Parent/Projects\"\r\n{tag} OK done\r\n"
            )
        } else if command.starts_with("CAPABILITY") {
            format!("* CAPABILITY IMAP4rev1 MOVE IDLE\r\n{tag} OK done\r\n")
        } else if command.starts_with("UID MOVE") {
            assert_eq!(command, "UID MOVE 42 \"Deleted\"");
            format!("{tag} OK moved\r\n")
        } else if command.starts_with("SELECT") {
            format!("* 1 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n{tag} OK [READ-WRITE] done\r\n")
        } else if command.starts_with("FETCH") {
            format!("* 1 FETCH (UID 42 FLAGS ())\r\n{tag} OK done\r\n")
        } else if command.starts_with("UID FETCH") {
            assert!(command.contains("BODY.PEEK[]"), "must not mark as read");
            format!(
                "* 1 FETCH (UID 42 BODY[] {{{}}}\r\n{RAW})\r\n{tag} OK done\r\n",
                RAW.len()
            )
        } else {
            format!("{tag} OK done\r\n")
        };
        stream.write_all(reply.as_bytes()).unwrap();
    }
}

fn client() -> imap::Client<TcpStream> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || serve(listener.accept().unwrap().0));

    let mut client = imap::Client::new(TcpStream::connect(address).unwrap());
    client.read_greeting().unwrap();
    client
}

#[test]
fn syncs_marks_moves_and_reads_back_from_the_cache() {
    let dir = std::env::temp_dir().join(format!("littera-test-{}", std::process::id()));
    let cache = Cache::at(dir.clone());
    let mut session = login(client(), "me@example.test", "secret").unwrap();

    let listed = folders::list(&mut session).unwrap();
    let labels: Vec<_> = listed.iter().map(|f| f.label.as_str()).collect();
    assert_eq!(labels, ["INBOX", "Deleted", "Projects"]);

    let mut inbox = FolderSync::new(3, "INBOX", Some(cache.clone()));
    inbox.sync(&mut session).unwrap();
    let message = inbox.messages().remove(0);
    assert_eq!((message.id.account, message.id.uid), (3, 42));
    assert_eq!(message.sender_name, "Ana Souza");
    assert_eq!(message.sender_email, "ana@example.test");
    assert_eq!(message.subject, "Reunião");
    assert!(message.unread && !message.flagged);
    assert!(message.html.as_deref().unwrap().contains("<b>certo</b>"));
    assert!(message.preview.starts_with("Olá"));

    inbox.mark(&mut session, 42, Mark::Starred(true)).unwrap();
    inbox.mark(&mut session, 42, Mark::Read(true)).unwrap();

    // Without any server, the next run shows the same thing.
    let offline = FolderSync::new(3, "INBOX", Some(cache.clone())).messages();
    assert_eq!(offline.len(), 1);
    assert!(!offline[0].unread && offline[0].flagged);

    inbox.move_to(&mut session, 42, "Deleted").unwrap();
    assert!(inbox.messages().is_empty());
    assert!(
        FolderSync::new(3, "INBOX", Some(cache.clone()))
            .messages()
            .is_empty()
    );

    cache.clear().unwrap();
    assert!(!dir.exists());
}

#[test]
fn a_refused_password_is_reported_as_rejected() {
    let error = login(client(), "me@example.test", "wrong").err().unwrap();
    assert_eq!(error, MailError::Rejected);
}
