//! Runs the real protocol code against a scripted server on localhost.
//! Plain TCP is only used here; `connect` always requires TLS.

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    thread,
};

use super::{InboxSync, MailError, connection::login};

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
fn syncs_the_inbox_and_marks_as_read() {
    let mut session = login(client(), "me@example.test", "secret").unwrap();
    let mut inbox = InboxSync::new(3);

    let messages = inbox.sync(&mut session).unwrap();
    assert_eq!(messages.len(), 1);
    let message = &messages[0];
    assert_eq!((message.id.account, message.id.uid), (3, 42));
    assert_eq!(message.sender_name, "Ana Souza");
    assert_eq!(message.sender_email, "ana@example.test");
    assert_eq!(message.subject, "Reunião");
    assert!(message.unread);
    assert!(message.html.as_deref().unwrap().contains("<b>certo</b>"));
    assert!(message.preview.starts_with("Olá"));

    inbox.mark_seen(&mut session, 42).unwrap();
}

#[test]
fn a_refused_password_is_reported_as_rejected() {
    let error = login(client(), "me@example.test", "wrong").err().unwrap();
    assert_eq!(error, MailError::Rejected);
}
