use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use gpui::{AppContext, Context, EventEmitter, Task};

use crate::{
    accounts::{credentials, oauth, store},
    config::oauth_apps,
    notifications::Tracker,
    mail::{
        engine::{self, Command, Credentials, Event, MailError, Mark, WorkerHandle},
        models::{Address, Account, AccountScope, AuthKind, Folder, ImapSettings, Message, MessageId, Role},
    },
    storage::cache::Cache,
};

use super::Outbox;

/// What the sign-in form collects.
pub struct NewAccount {
    pub name: String,
    pub email: String,
    pub password: String,
    pub imap: ImapSettings,
    pub auth: AuthKind,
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

/// A sign-in waiting for the person to finish in the browser.
struct BrowserSignIn {
    cancel: Arc<AtomicBool>,
    _task: Task<()>,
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
    browser: Option<BrowserSignIn>,
    pub(super) outbox: Outbox,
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
            browser: None,
            outbox: Outbox::default(),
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

    pub fn account(&self, id: u32) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }

    /// Everyone seen in the downloaded mail, most frequent first.
    pub fn contacts(&self) -> Vec<Address> {
        let mut seen: HashMap<String, (usize, Address)> = HashMap::new();
        for message in self.everything(AccountScope::All) {
            let sender = Address {
                name: Some(message.sender_name.clone())
                    .filter(|name| *name != message.sender_email),
                email: message.sender_email.clone(),
            };
            let others = message.to.iter().chain(&message.cc).cloned();
            for address in std::iter::once(sender).chain(others) {
                let key = address.email.to_lowercase();
                let own = |a: &Account| a.email.eq_ignore_ascii_case(&key);
                if key.is_empty() || self.accounts.iter().any(own) {
                    continue;
                }
                let entry = seen.entry(key).or_insert((0, address.clone()));
                entry.0 += 1;
                if entry.1.name.is_none() {
                    entry.1.name = address.name;
                }
            }
        }
        let mut contacts: Vec<_> = seen.into_values().collect();
        contacts.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.email.cmp(&b.1.email)));
        contacts.into_iter().map(|(_, address)| address).collect()
    }

    pub(super) fn command(&mut self, account: u32, command: Command) {
        if let Some(mailbox) = self.mailboxes.get(&account) {
            mailbox.connection.worker.send(command);
        }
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
            auth: new.auth,
            smtp: existing.and_then(|a| a.smtp.clone()),
            signature: existing.map(|a| a.signature.clone()).unwrap_or_default(),
        };
        let connection = Self::connect(account.clone(), Credentials::New(new.password), cx);
        self.pending = Some((account, connection));
        self.login = LoginStatus::Connecting;
        cx.notify();
    }

    /// Signs in through the provider's page, opened in the browser.
    pub fn sign_in_with(&mut self, kind: AuthKind, cx: &mut Context<Self>) {
        let apps = oauth_apps::load();
        let pending = match oauth::begin(kind, &apps) {
            Ok(pending) => pending,
            Err(error) => {
                self.login = LoginStatus::Failed(MailError::Protocol(error));
                cx.notify();
                return;
            }
        };
        cx.open_url(&pending.url);
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let finished =
            cx.background_spawn(async move { oauth::finish(pending, &apps, &cancelled) });
        let task = cx.spawn(async move |state, cx| {
            let outcome = finished.await;
            let _ = state.update(cx, |state, cx| {
                state.browser = None;
                match (outcome, oauth::imap_server(kind)) {
                    (Ok(signed), Some(imap)) => state.sign_in(
                        NewAccount {
                            name: signed.name,
                            email: signed.email,
                            password: signed.refresh_token,
                            imap,
                            auth: kind,
                        },
                        cx,
                    ),
                    (Err(error), _) => {
                        state.login = LoginStatus::Failed(MailError::Protocol(error));
                        cx.notify();
                    }
                    (Ok(_), None) => {}
                }
            });
        });
        self.browser = Some(BrowserSignIn {
            cancel,
            _task: task,
        });
        self.login = LoginStatus::Connecting;
        cx.notify();
    }

    /// Abandons a sign-in in progress and forgets any error shown.
    pub fn cancel_sign_in(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        if let Some(browser) = self.browser.take() {
            browser.cancel.store(true, Ordering::Relaxed);
        }
        self.login = LoginStatus::Idle;
        cx.notify();
    }

    /// Saves changes to an account's name, signature or servers, reconnecting when
    /// the incoming server changed.
    pub fn update_account(&mut self, account: Account, cx: &mut Context<Self>) {
        let Some(existing) = self.accounts.iter_mut().find(|a| a.id == account.id) else {
            return;
        };
        let previous = std::mem::replace(existing, account.clone());
        self.persist(cx);
        if previous.imap != account.imap {
            // The password is filed under the server's name.
            let (from, to) = (previous, account);
            let refiled = cx.background_spawn(async move {
                if from.imap.host != to.imap.host
                    && let Err(error) = credentials::moved(&from, &to)
                {
                    eprintln!("could not move the saved password: {error}");
                }
                to
            });
            cx.spawn(async move |state, cx| {
                let account = refiled.await;
                let _ = state.update(cx, |state, cx| {
                    let connection = Self::connect(account.clone(), Credentials::Stored, cx);
                    if let Some(mailbox) = state.mailboxes.get_mut(&account.id) {
                        mailbox.connection = connection;
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    pub fn clear_cache(&mut self) {
        for mailbox in self.mailboxes.values() {
            mailbox.connection.worker.send(Command::ClearCache);
        }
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

    /// Every loaded message of the accounts in `scope`, whatever its folder, except
    /// Spam and Trash. Newest first.
    pub fn everything(&self, scope: AccountScope) -> Vec<Arc<Message>> {
        let mut messages: Vec<_> = self
            .mailboxes
            .iter()
            .filter(|(id, _)| scope.includes(**id))
            .flat_map(|(_, mailbox)| {
                let hidden: Vec<&str> = mailbox
                    .folders
                    .iter()
                    .filter(|f| matches!(f.role, Some(Role::Junk | Role::Trash)))
                    .map(|f| f.name.as_str())
                    .collect();
                mailbox
                    .contents
                    .iter()
                    .filter(move |(name, _)| !hidden.contains(&&***name))
                    .flat_map(|(_, messages)| messages)
            })
            .cloned()
            .collect();
        messages.sort_by_key(|m| std::cmp::Reverse((m.received, m.id.uid)));
        messages
    }

    /// Fetches further back in the folders behind `view`.
    pub fn load_older(&mut self, scope: AccountScope, view: &View) {
        self.for_view(scope, view, Command::Older);
    }

    pub fn search_server(&mut self, scope: AccountScope, view: &View, words: &str) {
        self.for_view(scope, view, |folder| Command::Search {
            folder,
            words: words.to_string(),
        });
    }

    fn for_view(
        &self,
        scope: AccountScope,
        view: &View,
        command: impl Fn(Arc<str>) -> Command,
    ) {
        for (id, mailbox) in &self.mailboxes {
            if scope.includes(*id)
                && let Some(folder) = view.folder(*id, &mailbox.folders)
            {
                mailbox.connection.worker.send(command(folder));
            }
        }
    }

    /// The role of the folder holding the message.
    pub fn role_of(&self, message: &Message) -> Option<Role> {
        self.mailboxes
            .get(&message.id.account)?
            .folders
            .iter()
            .find(|f| f.name == *message.folder)
            .and_then(|f| f.role)
    }

    /// Every folder of one account, to move a message into.
    pub fn folders(&self, account: u32) -> Vec<Folder> {
        self.mailboxes
            .get(&account)
            .map(|mailbox| mailbox.folders.clone())
            .unwrap_or_default()
    }

    /// Takes a message off the screen and tells the worker what became of it.
    fn take(
        &mut self,
        id: MessageId,
        command: impl FnOnce(Arc<str>) -> Command,
        cx: &mut Context<Self>,
    ) {
        let Some(message) = self.message(id) else {
            return;
        };
        if let Some(mailbox) = self.mailboxes.get_mut(&id.account) {
            for messages in mailbox.contents.values_mut() {
                messages.retain(|m| m.id != id);
            }
            mailbox
                .connection
                .worker
                .send(command(message.folder.clone()));
            cx.notify();
        }
    }

    pub fn delete_forever(&mut self, id: MessageId, cx: &mut Context<Self>) {
        self.take(id, |folder| Command::Delete { folder, uid: id.uid }, cx);
    }

    pub fn move_to_folder(&mut self, id: MessageId, destination: String, cx: &mut Context<Self>) {
        self.take(
            id,
            |folder| Command::MoveTo {
                folder,
                uid: id.uid,
                destination,
            },
            cx,
        );
    }

    pub fn set_read(&mut self, id: MessageId, read: bool, cx: &mut Context<Self>) {
        if self.message(id).is_some_and(|m| m.unread == read) {
            self.mark(id, Mark::Read(read), cx);
        }
    }

    pub fn set_starred(&mut self, id: MessageId, starred: bool, cx: &mut Context<Self>) {
        if self.message(id).is_some_and(|m| m.flagged != starred) {
            self.mark(id, Mark::Starred(starred), cx);
        }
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
