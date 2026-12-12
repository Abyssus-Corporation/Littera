use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::Duration,
};

use super::{Command, Credentials, Event, WorkerHandle};
use crate::{
    accounts::credentials,
    mail::{
        imap::{self, ImapSession, InboxSync, MailError},
        models::Account,
    },
};

const POLL_EVERY: Duration = Duration::from_secs(60);
const RETRY_AFTER: Duration = Duration::from_secs(20);

/// Starts the thread that owns one account's connection.
pub fn spawn(
    account: Account,
    credentials: Credentials,
    events: async_channel::Sender<Event>,
) -> WorkerHandle {
    let (commands, receiver) = mpsc::channel();
    let id = account.id;
    let failure = events.clone();

    let spawned = thread::Builder::new()
        .name(format!("mail-{id}"))
        .spawn(move || run(account, credentials, receiver, events));
    if let Err(error) = spawned {
        let _ = failure.send_blocking(Event::Failed(MailError::Protocol(error.to_string())));
    }

    WorkerHandle(commands)
}

fn run(
    account: Account,
    source: Credentials,
    commands: Receiver<Command>,
    events: async_channel::Sender<Event>,
) {
    let id = account.id;
    // Sends only fail when the app is closing.
    let emit = |event| events.send_blocking(event).is_ok();
    let fail = |error| emit(Event::Failed(error));

    let (password, is_new) = match source {
        Credentials::New(password) => (password, true),
        Credentials::Stored => match credentials::load(&account) {
            Ok(password) => (password, false),
            Err(error) => {
                fail(MailError::Keychain(error));
                return;
            }
        },
    };
    let open = || imap::connect(&account.imap, &account.email, &password);

    // The first connection decides whether a sign-in worked, so it is not retried
    // for a new password.
    let mut session = match open() {
        Ok(session) => Some(session),
        Err(error) => {
            let retry = !is_new && matches!(error, MailError::Connection(_));
            if !fail(error) || !retry {
                return;
            }
            None
        }
    };

    // A sign-in the user gave up on must not leave a password behind.
    if events.is_closed() {
        return;
    }
    if is_new && let Err(error) = credentials::save(&account, &password) {
        fail(MailError::Keychain(error));
        return;
    }
    if session.is_some() && !emit(Event::Connected) {
        return;
    }

    let mut inbox = InboxSync::new(id);
    loop {
        let wait = match sync(&mut session, &mut inbox, &open) {
            Ok(messages) => {
                if !emit(Event::Inbox(messages)) {
                    return;
                }
                POLL_EVERY
            }
            Err(error) => {
                session = None;
                let rejected = error == MailError::Rejected;
                if !fail(error) || rejected {
                    return;
                }
                RETRY_AFTER
            }
        };

        // Serve commands until something asks for a new sync.
        loop {
            match commands.recv_timeout(wait) {
                Ok(Command::Refresh) | Err(RecvTimeoutError::Timeout) => break,
                Ok(Command::MarkSeen(uid)) => {
                    if let Some(open_session) = &mut session
                        && let Err(error) = inbox.mark_seen(open_session, uid)
                    {
                        fail(error);
                        break;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

fn sync(
    session: &mut Option<ImapSession>,
    inbox: &mut InboxSync,
    open: &impl Fn() -> Result<ImapSession, MailError>,
) -> Result<Vec<std::sync::Arc<crate::mail::models::Message>>, MailError> {
    let session = match session {
        Some(session) => session,
        None => session.insert(open()?),
    };
    inbox.sync(session)
}
