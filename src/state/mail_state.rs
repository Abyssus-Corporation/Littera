use std::{collections::HashMap, sync::Arc};

use gpui::{AppContext, Context, EventEmitter, Task};

use crate::{
    accounts::{credentials, store},
    notifications::Tracker,
    mail::{
        engine::{self, Command, Credentials, Event, MailError, Mark, WorkerHandle},
        models::{Account, AccountScope, Folder, ImapSettings, Message, MessageId, Role},
    },
    storage::cache::Cache,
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

/// What the message list is showing.
#[derive(Clone, PartialEq, Eq)]
pub enum View {
    Role(Role),
    /// Starred messages of the inbox.
    Starred,
    /// A folder of one account.
    Custom {
        account: u32,
        name: Arc<str>,
    },
}

impl View {
    /// Server name of the folder behind this view, for one account.
    fn folder(&self, account: u32, folders: &[Folder]) -> Option<Arc<str>> {
        match self {
            Self::Role(Role::Inbox) | Self::Starred => Some("INBOX".into()),
            Self::Role(role) => folders
                .iter()
                .find(|f| f.role == Some(*role))
                .map(|f| f.name.as_str().into()),
            Self::Custom {
                account: owner,
                name,
            } => (*owner == account).then(|| name.clone()),
        }
    }
}

struct Mailbox {
    connection: Connection,
    folders: Vec<Folder>,
    contents: HashMap<Arc<str>, Vec<Arc<Message>>>,
    failure: Option<MailError>,
}

impl Mailbox {
    fn new(connection: Connection) -> Self {
        Self {
            connection,
            folders: Vec::new(),
            contents: HashMap::new(),
            failure: None,
        }
    }
}

/// A worker and the task listening to it. Dropping it silences and stops the worker.
struct Connection {
    worker: WorkerHandle,
    _listener: Task<()>,
}

/// Emitted when a sign-in succeeds.
pub struct SignedIn(pub u32);

/// Emitted when unread mail shows up in an inbox.
pub struct NewMail(pub Vec<Arc<Message>>);

pub struct MailState {
    accounts: Vec<Account>,
    mailboxes: HashMap<u32, Mailbox>,
    /// Sign-in in progress; only becomes an account if the server accepts it.
    pending: Option<(Account, Connection)>,
    login: LoginStatus,
    tracker: Tracker,
}

impl EventEmitter<SignedIn> for MailState {}
impl EventEmitter<NewMail> for MailState {}

impl MailState {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut state = Self {
            accounts: store::load(),
            mailboxes: HashMap::new(),
            pending: None,
            login: LoginStatus::Idle,
            tracker: Tracker::load(),
        };
        for account in state.accounts.clone() {
            let id = account.id;
            let mailbox = Mailbox::new(Self::connect(account, Credentials::Stored, cx));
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

    /// Messages of `view` for the accounts in `scope`, newest first.
    pub fn messages(&self, scope: AccountScope, view: &View) -> Vec<Arc<Message>> {
        let mut messages: Vec<_> = self
            .mailboxes
            .iter()
            .filter(|(id, _)| scope.includes(**id))
            .filter_map(|(id, mailbox)| mailbox.contents.get(&view.folder(*id, &mailbox.folders)?))
            .flatten()
            .filter(|m| *view != View::Starred || m.flagged)
            .cloned()
            .collect();
        messages.sort_by_key(|m| std::cmp::Reverse((m.received, m.id.uid)));
        messages
    }

    /// The loaded message with this id.
    pub fn message(&self, id: MessageId) -> Option<Arc<Message>> {
        self.mailboxes
            .get(&id.account)?
            .contents
            .values()
            .flatten()
            .find(|m| m.id == id)
            .cloned()
    }

    pub fn inbox_unread(&self, scope: AccountScope) -> usize {
        self.messages(scope, &View::Role(Role::Inbox))
            .iter()
            .filter(|m| m.unread)
            .count()
    }

    /// Folders without a role, with the account each belongs to.
    pub fn custom_folders(&self, scope: AccountScope) -> Vec<(u32, Folder)> {
        self.accounts
            .iter()
            .filter(|a| scope.includes(a.id))
            .filter_map(|a| Some((a.id, self.mailboxes.get(&a.id)?)))
            .flat_map(|(id, mailbox)| {
                mailbox
                    .folders
                    .iter()
                    .filter(|f| f.role.is_none())
                    .map(move |f| (id, f.clone()))
            })
            .collect()
    }

    /// The worst status of `view` among the accounts in `scope`.
    pub fn status(&self, scope: AccountScope, view: &View) -> InboxStatus {
        let mailboxes = || self.mailboxes.iter().filter(|(id, _)| scope.includes(**id));
        if let Some(error) = mailboxes().find_map(|(_, m)| m.failure.clone()) {
            InboxStatus::Failed(error)
        } else if mailboxes().any(|(id, m)| {
            view.folder(*id, &m.folders)
                .is_some_and(|folder| !m.contents.contains_key(&folder))
        }) {
            InboxStatus::Syncing
        } else {
            InboxStatus::Ready
        }
    }

    /// Asks the workers to fetch what `view` shows.
    pub fn open(&mut self, scope: AccountScope, view: &View) {
        for (id, mailbox) in &self.mailboxes {
            if scope.includes(*id)
                && let Some(folder) = view.folder(*id, &mailbox.folders)
            {
                mailbox.connection.worker.send(Command::Open(folder));
            }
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
        if let Some(mailbox) = self.mailboxes.remove(&id) {
            mailbox.connection.worker.forget();
        }
        if let Some(index) = self.accounts.iter().position(|a| a.id == id) {
            let account = self.accounts.remove(index);
            self.tracker.forget(&account);
            cx.background_spawn(async move {
                if let Err(error) = credentials::delete(&account) {
                    eprintln!("could not remove the saved password: {error}");
                }
                if let Some(Err(error)) = Cache::for_account(&account).map(|c| c.clear()) {
                    eprintln!("could not remove the cached mail: {error}");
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
            mailbox.failure = None;
            // A worker that gave up is started again.
            if !mailbox.connection.worker.send(Command::Refresh) {
                mailbox.connection = Self::connect(account, Credentials::Stored, cx);
            }
        }
        cx.notify();
    }

    pub fn mark_read(&mut self, id: MessageId, cx: &mut Context<Self>) {
        if self.message(id).is_some_and(|m| m.unread) {
            self.mark(id, Mark::Read(true), cx);
        }
    }

    pub fn toggle_star(&mut self, id: MessageId, cx: &mut Context<Self>) {
        if let Some(starred) = self.message(id).map(|m| !m.flagged) {
            self.mark(id, Mark::Starred(starred), cx);
        }
    }

    /// Changes a flag, showing it at once and telling the server.
    fn mark(&mut self, id: MessageId, mark: Mark, cx: &mut Context<Self>) {
        let Some(mailbox) = self.mailboxes.get_mut(&id.account) else {
            return;
        };
        let found = mailbox.contents.values_mut().flatten().find(|m| m.id == id);
        if let Some(message) = found {
            let changed = Arc::make_mut(message);
            match mark {
                Mark::Read(read) => changed.unread = !read,
                Mark::Starred(starred) => changed.flagged = starred,
            }
            mailbox.connection.worker.send(Command::Mark {
                folder: message.folder.clone(),
                uid: id.uid,
                mark,
            });
            cx.notify();
        }
    }

    /// Archives or trashes. A message already there stays where it is: nothing is
    /// ever deleted for good.
    pub fn move_message(&mut self, id: MessageId, to: Role, cx: &mut Context<Self>) -> bool {
        let Some(message) = self.message(id) else {
            return false;
        };
        let Some(mailbox) = self.mailboxes.get_mut(&id.account) else {
            return false;
        };
        let there = mailbox
            .folders
            .iter()
            .any(|f| f.role == Some(to) && f.name == *message.folder);
        if there {
            return false;
        }
        for messages in mailbox.contents.values_mut() {
            messages.retain(|m| m.id != id);
        }
        mailbox.connection.worker.send(Command::Move {
            folder: message.folder.clone(),
            uid: id.uid,
            to,
        });
        cx.notify();
        true
    }

    fn apply(&mut self, id: u32, event: Event, cx: &mut Context<Self>) {
        // A pending sign-in may share its id with the account it is replacing.
        let from_pending = self.pending.as_ref().is_some_and(|(a, _)| a.id == id);
        match event {
            Event::Connected => {
                if let Some((account, connection)) = self.pending.take_if(|(a, _)| a.id == id) {
                    self.accounts.retain(|a| a.id != id);
                    self.accounts.push(account);
                    self.mailboxes.insert(id, Mailbox::new(connection));
                    self.login = LoginStatus::Idle;
                    self.persist(cx);
                    cx.emit(SignedIn(id));
                }
            }
            Event::Folders(folders) => {
                if let Some(mailbox) = self.mailboxes.get_mut(&id) {
                    mailbox.folders = folders;
                }
            }
            Event::Messages { folder, messages } => {
                if &*folder == "INBOX"
                    && let Some(account) = self.accounts.iter().find(|a| a.id == id)
                {
                    let arrived = self.tracker.arrivals(account, &messages);
                    if !arrived.is_empty() {
                        cx.emit(NewMail(arrived));
                    }
                }
                if let Some(mailbox) = self.mailboxes.get_mut(&id) {
                    mailbox.contents.insert(folder, messages);
                    mailbox.failure = None;
                }
            }
            Event::Failed(error) => {
                if from_pending {
                    self.pending = None;
                    self.login = LoginStatus::Failed(error);
                } else if let Some(mailbox) = self.mailboxes.get_mut(&id) {
                    mailbox.failure = Some(error);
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
