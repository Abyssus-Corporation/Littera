//! Mail on its way out: held for a few seconds so it can be called back, then sent.

use std::time::Duration;

use gpui::{AppContext, Context, Task};

use super::{MailState, Preferences};
use crate::{
    accounts::{auth, credentials},
    compose::Draft,
    mail::{
        engine::Command,
        models::{Account, Role},
        smtp::{self, SendError},
    },
};

#[derive(Default)]
pub enum Outbox {
    #[default]
    Empty,
    /// Not sent yet; dropping the task calls it off.
    Waiting(Draft, #[allow(dead_code, reason = "held so the send stays scheduled")] Task<()>),
    Sending,
    Sent,
    Failed(Draft, SendError),
}

/// A `Sent` notice goes away by itself.
const NOTICE: Duration = Duration::from_secs(4);

impl MailState {
    pub fn outbox(&self) -> &Outbox {
        &self.outbox
    }

    /// Whether another message can be queued.
    pub fn can_send(&self) -> bool {
        !matches!(self.outbox, Outbox::Waiting(..) | Outbox::Sending)
    }

    /// Checks the draft can be sent, then queues it.
    pub fn send(&mut self, draft: Draft, cx: &mut Context<Self>) -> Result<(), SendError> {
        let account = self
            .account(draft.account)
            .ok_or(SendError::NoRecipient)?
            .clone();
        let message = smtp::build(&account, &draft, true)?;
        let queued = draft.clone();
        let wait = Duration::from_secs(Preferences::get(cx).undo_seconds.into());
        let task = cx.spawn(async move |state, cx| {
            cx.background_executor().timer(wait).await;
            let marked = state.update(cx, |state, cx| {
                state.outbox = Outbox::Sending;
                cx.notify();
            });
            if marked.is_err() {
                return;
            }
            let sender = account.clone();
            let wire = message.formatted();
            let sent = cx
                .background_spawn(async move {
                    let secret = credentials::load(&sender)
                        .and_then(|stored| auth::secret(&sender, &stored))
                        .map_err(SendError::Server)?;
                    smtp::send(&sender, &secret, &message)
                })
                .await;
            let done = state.update(cx, |state, cx| {
                match sent {
                    Ok(()) => {
                        state.keep_copy(&account, wire);
                        state.outbox = Outbox::Sent;
                    }
                    Err(error) => state.outbox = Outbox::Failed(draft, error),
                }
                cx.notify();
            });
            if done.is_err() {
                return;
            }
            cx.background_executor().timer(NOTICE).await;
            let _ = state.update(cx, |state, cx| {
                if matches!(state.outbox, Outbox::Sent) {
                    state.outbox = Outbox::Empty;
                    cx.notify();
                }
            });
        });
        self.outbox = Outbox::Waiting(queued, task);
        cx.notify();
        Ok(())
    }

    /// Takes back a message still waiting, or one that failed, to edit it again.
    pub fn recall(&mut self, cx: &mut Context<Self>) -> Option<Draft> {
        cx.notify();
        match std::mem::take(&mut self.outbox) {
            Outbox::Waiting(draft, _) | Outbox::Failed(draft, _) => Some(draft),
            other => {
                self.outbox = other;
                None
            }
        }
    }

    /// Stores the draft in the Drafts folder on the server.
    pub fn save_draft(&mut self, draft: &Draft) {
        let Some(account) = self.account(draft.account) else {
            return;
        };
        match smtp::build(account, draft, false) {
            Ok(message) => self.append(draft.account, Role::Drafts, message.formatted()),
            // A half-typed address: keep the text and leave the recipients out.
            Err(_) => {
                let bare = Draft {
                    to: String::new(),
                    cc: String::new(),
                    bcc: String::new(),
                    ..draft.clone()
                };
                if let Ok(message) = smtp::build(account, &bare, false) {
                    self.append(draft.account, Role::Drafts, message.formatted());
                }
            }
        }
    }

    fn keep_copy(&mut self, account: &Account, wire: Vec<u8>) {
        // Gmail files what it sends on its own.
        if account.imap.host != "imap.gmail.com" {
            self.append(account.id, Role::Sent, wire);
        }
    }

    fn append(&mut self, account: u32, to: Role, raw: Vec<u8>) {
        self.command(account, Command::Append { to, raw });
    }
}
