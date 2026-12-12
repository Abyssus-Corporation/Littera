use std::{collections::HashMap, sync::Arc};

use gpui::{AppContext, Context, EventEmitter, Task};

use crate::{
    accounts::{credentials, store},
    mail::{
        engine::{self, Command, Credentials, Event, MailError, WorkerHandle},
        models::{Account, AccountScope, ImapSettings, Message, MessageId},
    },
};

/// What the sign-in form collects.
pub struct NewAccount {
    pub name: String,
    pub email: String,
    pub password: String,
    pub imap: ImapSettings,
}

#[derive(Clone, PartialEq)]
pub enum LoginStatus {
    Idle,
    Connecting,
    Failed(MailError),
}

#[derive(Clone, PartialEq)]
pub enum InboxStatus {
    Syncing,
    Ready,
    Failed(MailError),
}

struct Mailbox {
    connection: Connection,
    messages: Vec<Arc<Message>>,
    status: InboxStatus,
}

/// A worker and the task listening to it. Dropping it silences and stops the worker.
struct Connection {
    worker: WorkerHandle,
    _listener: Task<()>,
}

/// Emitted when a sign-in succeeds.
pub struct SignedIn(pub u32);

pub struct MailState {
    accounts: Vec<Account>,
    mailboxes: HashMap<u32, Mailbox>,
    /// Sign-in in progress; only becomes an account if the server accepts it.
    pending: Option<(Account, Connection)>,
    login: LoginStatus,
}

impl EventEmitter<SignedIn> for MailState {}

impl MailState {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut state = Self {
            accounts: store::load(),
            mailboxes: HashMap::new(),
            pending: None,
            login: LoginStatus::Idle,
        };
        for account in state.accounts.clone() {
            let id = account.id;
            let mailbox = Mailbox {
                connection: Self::connect(account, Credentials::Stored, cx),
                messages: Vec::new(),
                status: InboxStatus::Syncing,
            };
            state.mailboxes.insert(id, mailbox);
        }
        state
    }

    /// Starts a worker and the only path from its thread back into the UI.
    fn connect(account: Account, credentials: Credentials, cx: &mut Context<Self>) -> Connection {
        let id = account.id;
        let (events, receiver) = async_channel::unbounded();
        let worker = engine::spawn(account, credentials, events);
        let listener = cx.spawn(async move |state, cx| {
            while let Ok(event) = receiver.recv().await {
                let applied = state.update(cx, |state, cx| state.apply(id, event, cx));
                if applied.is_err() {
                    break;
                }
            }
        });

        Connection {
            worker,
            _listener: listener,
        }
    }

    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    pub fn login_status(&self) -> &LoginStatus {
        &self.login
    }

    /// Messages of the accounts in `scope`, newest first.
    pub fn messages(&self, scope: AccountScope) -> Vec<Arc<Message>> {
        let mut messages: Vec<_> = self
            .mailboxes
            .iter()
            .filter(|(id, _)| scope.includes(**id))
            .flat_map(|(_, mailbox)| mailbox.messages.iter().cloned())
            .collect();
        messages.sort_by_key(|m| std::cmp::Reverse((m.received, m.id.uid)));
        messages
    }

    /// The worst status among the accounts in `scope`.
    pub fn status(&self, scope: AccountScope) -> InboxStatus {
        let statuses = || {
            self.mailboxes
                .iter()
                .filter(|(id, _)| scope.includes(**id))
                .map(|(_, mailbox)| &mailbox.status)
        };
        if let Some(failed) = statuses().find(|s| matches!(s, InboxStatus::Failed(_))) {
            failed.clone()
        } else if statuses().any(|s| *s == InboxStatus::Syncing) {
            InboxStatus::Syncing
        } else {
            InboxStatus::Ready
        }
    }

    pub fn sign_in(&mut self, new: NewAccount, cx: &mut Context<Self>) {
        let existing = self
            .accounts
            .iter()
            .find(|a| a.email.eq_ignore_ascii_case(&new.email) && a.imap == new.imap);
        let account = Account {
            // Signing in again to a known account replaces its password.
            id: existing.map_or_else(
                || self.accounts.iter().map(|a| a.id).max().unwrap_or(0) + 1,
                |a| a.id,
            ),
            name: new.name,
            email: new.email,
            imap: new.imap,
        };
        let connection = Self::connect(account.clone(), Credentials::New(new.password), cx);
        self.pending = Some((account, connection));
        self.login = LoginStatus::Connecting;
        cx.notify();
    }

    /// Abandons a sign-in in progress and forgets any error shown.
    pub fn cancel_sign_in(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.login = LoginStatus::Idle;
        cx.notify();
    }

    /// Signs out: stops the worker and deletes the saved password.
    pub fn remove_account(&mut self, id: u32, cx: &mut Context<Self>) {
        self.mailboxes.remove(&id);
        if let Some(index) = self.accounts.iter().position(|a| a.id == id) {
            let account = self.accounts.remove(index);
            cx.background_spawn(async move {
                if let Err(error) = credentials::delete(&account) {
                    eprintln!("could not remove the saved password: {error}");
                }
            })
            .detach();
            self.persist(cx);
        }
        cx.notify();
    }

    pub fn refresh(&mut self, scope: AccountScope, cx: &mut Context<Self>) {
        for account in self.accounts.clone() {
            let Some(mailbox) = self
                .mailboxes
                .get_mut(&account.id)
                .filter(|_| scope.includes(account.id))
            else {
                continue;
            };
            mailbox.status = InboxStatus::Syncing;
            // A worker that gave up is started again.
            if !mailbox.connection.worker.send(Command::Refresh) {
                mailbox.connection = Self::connect(account, Credentials::Stored, cx);
            }
        }
        cx.notify();
    }

    pub fn mark_read(&mut self, id: MessageId, cx: &mut Context<Self>) {
        let Some(mailbox) = self.mailboxes.get_mut(&id.account) else {
            return;
        };
        if let Some(message) = mailbox.messages.iter_mut().find(|m| m.id == id)
            && message.unread
        {
            Arc::make_mut(message).unread = false;
            mailbox.connection.worker.send(Command::MarkSeen(id.uid));
            cx.notify();
        }
    }

    fn apply(&mut self, id: u32, event: Event, cx: &mut Context<Self>) {
        // A pending sign-in may share its id with the account it is replacing.
        let from_pending = self.pending.as_ref().is_some_and(|(a, _)| a.id == id);
        match event {
            Event::Connected => {
                if let Some((account, connection)) = self.pending.take_if(|(a, _)| a.id == id) {
                    self.accounts.retain(|a| a.id != id);
                    self.accounts.push(account);
                    self.mailboxes.insert(
                        id,
                        Mailbox {
                            connection,
                            messages: Vec::new(),
                            status: InboxStatus::Syncing,
                        },
                    );
                    self.login = LoginStatus::Idle;
                    self.persist(cx);
                    cx.emit(SignedIn(id));
                }
            }
            Event::Inbox(messages) => {
                if let Some(mailbox) = self.mailboxes.get_mut(&id) {
                    mailbox.messages = messages;
                    mailbox.status = InboxStatus::Ready;
                }
            }
            Event::Failed(error) => {
                if from_pending {
                    self.pending = None;
                    self.login = LoginStatus::Failed(error);
                } else if let Some(mailbox) = self.mailboxes.get_mut(&id) {
                    mailbox.status = InboxStatus::Failed(error);
                }
            }
        }
        cx.notify();
    }

    fn persist(&self, cx: &mut Context<Self>) {
        let accounts = self.accounts.clone();
        cx.background_spawn(async move {
            if let Err(error) = store::save(&accounts) {
                eprintln!("could not save the account list: {error}");
            }
        })
        .detach();
    }
}
