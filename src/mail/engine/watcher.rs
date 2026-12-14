//! A second connection that sits in IMAP IDLE, so new mail shows up as it arrives.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use imap::{extensions::idle::WaitOutcome, types::UnsolicitedResponse};

use super::Command;
use crate::{
    accounts::auth,
    mail::{
        imap::{self as mail_imap, MailError},
        models::Account,
    },
};

/// How often IDLE is renewed, which is also how long stopping may take.
const IDLE_FOR: Duration = Duration::from_secs(60);
const RETRY_AFTER: Duration = Duration::from_secs(30);

/// Ends the watcher when dropped.
pub struct Watcher(Arc<AtomicBool>);

impl Drop for Watcher {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub fn spawn(account: Account, password: String, commands: mpsc::Sender<Command>) -> Watcher {
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let spawned = thread::Builder::new()
        .name(format!("idle-{}", account.id))
        .spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                match watch(&account, &password, &commands, &stopped) {
                    Ok(()) | Err(MailError::Rejected) => return,
                    Err(_) => thread::sleep(RETRY_AFTER),
                }
            }
        });
    if let Err(error) = spawned {
        // Periodic checks still find new mail.
        eprintln!("could not watch for new mail: {error}");
    }
    Watcher(stop)
}

/// Returns when stopped or when the server has no IDLE.
fn watch(
    account: &Account,
    password: &str,
    commands: &mpsc::Sender<Command>,
    stop: &AtomicBool,
) -> Result<(), MailError> {
    let secret = auth::secret(account, password).map_err(MailError::Connection)?;
    let mut session = mail_imap::connect(&account.imap, &account.email, &secret)?;
    if !session.capabilities()?.has_str("IDLE") {
        return Ok(());
    }
    session.examine("INBOX")?;

    while !stop.load(Ordering::Relaxed) {
        let outcome = session
            .idle()
            .timeout(IDLE_FOR)
            .keepalive(false)
            .wait_while(|response| {
                !matches!(
                    response,
                    UnsolicitedResponse::Exists(_)
                        | UnsolicitedResponse::Expunge(_)
                        | UnsolicitedResponse::Fetch { .. }
                )
            })?;
        if matches!(outcome, WaitOutcome::MailboxChanged)
            && commands.send(Command::Refresh).is_err()
        {
            break;
        }
    }
    Ok(())
}
