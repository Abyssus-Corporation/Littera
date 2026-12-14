use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

use super::{Command, Credentials, Event, WorkerHandle, watcher};
use crate::{
    accounts::{auth, credentials},
    mail::{
        imap::{self, FolderSync, ImapSession, MailError},
        models::{Account, Folder, Role},
    },
    storage::cache::Cache,
};

/// Fallback for servers without IDLE, and for folders IDLE does not watch.
const POLL_EVERY: Duration = Duration::from_secs(120);
const RETRY_AFTER: Duration = Duration::from_secs(20);
const INBOX: &str = "INBOX";

/// Starts the thread that owns one account's connection.
pub fn spawn(
    account: Account,
    credentials: Credentials,
    events: async_channel::Sender<Event>,
) -> WorkerHandle {
    let (commands, receiver) = mpsc::channel();
    let id = account.id;
    let failure = events.clone();
    let own = commands.clone();
    let forget = Arc::new(AtomicBool::new(false));
    let forgotten = forget.clone();

    let spawned = thread::Builder::new()
        .name(format!("mail-{id}"))
        .spawn(move || {
            let cache = Cache::for_account(&account);
            run(account, credentials, own, receiver, events);
            if forgotten.load(Ordering::Relaxed)
                && let Some(Err(error)) = cache.map(|cache| cache.clear())
            {
                eprintln!("could not remove the cached mail: {error}");
            }
        });
    if let Err(error) = spawned {
        let _ = failure.send_blocking(Event::Failed(MailError::Protocol(error.to_string())));
    }

    WorkerHandle { commands, forget }
}

struct Worker {
    account: Account,
    cache: Option<Cache>,
    events: async_channel::Sender<Event>,
    session: Option<ImapSession>,
    folders: Vec<Folder>,
    synced: HashMap<Arc<str>, FolderSync>,
    /// Folder on screen, when it is not the inbox.
    open: Option<Arc<str>>,
}

impl Worker {
    /// `false` when nobody is listening any more.
    fn emit(&self, event: Event) -> bool {
        self.events.send_blocking(event).is_ok()
    }

    fn folder(&mut self, name: &Arc<str>) -> &mut FolderSync {
        let (account, cache) = (self.account.id, &self.cache);
        self.synced
            .entry(name.clone())
            .or_insert_with(|| FolderSync::new(account, name, cache.clone()))
    }

    fn show(&mut self, name: &Arc<str>) -> bool {
        let messages = self.folder(name).messages();
        self.emit(Event::Messages {
            folder: name.clone(),
            messages,
        })
    }

    /// What the cache has, before any network.
    fn show_cached(&mut self) {
        let Some(folders) = self.cache.as_ref().and_then(Cache::folders) else {
            return;
        };
        self.folders = folders
            .into_iter()
            .map(|(name, label, role)| Folder {
                name,
                label,
                role: role.and_then(role_from_code),
            })
            .collect();
        self.emit(Event::Folders(self.folders.clone()));
        self.show(&INBOX.into());
    }

    fn list_folders(&mut self) -> Result<(), MailError> {
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        self.folders = imap::list_folders(session)?;
        if let Some(cache) = &self.cache {
            let saved: Vec<_> = self
                .folders
                .iter()
                .map(|f| (f.name.clone(), f.label.clone(), f.role.map(|r| r as u8)))
                .collect();
            if let Err(error) = cache.save_folders(&saved) {
                eprintln!("could not cache the folder list: {error}");
            }
        }
        self.emit(Event::Folders(self.folders.clone()));
        Ok(())
    }

    fn sync(&mut self, name: &Arc<str>) -> Result<(), MailError> {
        // Taken out so the session and the folder can be borrowed together.
        let Some(mut session) = self.session.take() else {
            return Ok(());
        };
        let result = self.folder(name).sync(&mut session);
        self.session = Some(session);
        result?;
        self.show(name);
        Ok(())
    }

    /// Connects if needed, then brings the inbox and the folder on screen up to date.
    fn refresh(&mut self, password: &str) -> Result<(), MailError> {
        if self.session.is_none() {
            self.session = Some(open(&self.account, password)?);
            self.list_folders()?;
        }
        self.sync(&INBOX.into())?;
        if let Some(open) = self.open.clone() {
            self.sync(&open)?;
        }
        Ok(())
    }

    /// The folder playing `role`, created when the server has none.
    fn destination(&mut self, role: Role) -> Result<String, MailError> {
        if let Some(folder) = self.folders.iter().find(|f| f.role == Some(role)) {
            return Ok(folder.name.clone());
        }
        let name = match role {
            Role::Inbox => return Ok(INBOX.into()),
            Role::Sent => "Sent",
            Role::Drafts => "Drafts",
            Role::Archive => "Archive",
            Role::Trash => "Trash",
            Role::Junk => "Junk",
        };
        if let Some(session) = &mut self.session {
            session.create(name)?;
        }
        self.list_folders()?;
        Ok(name.into())
    }

    /// Runs `action` on a folder with the session, then shows the result.
    fn on_folder(
        &mut self,
        folder: &Arc<str>,
        action: impl FnOnce(&mut FolderSync, &mut ImapSession) -> Result<(), MailError>,
    ) -> Result<(), MailError> {
        let mut session = self.session.take().ok_or_else(offline)?;
        let result = action(self.folder(folder), &mut session);
        self.session = Some(session);
        result?;
        self.show(folder);
        Ok(())
    }

    fn apply(&mut self, command: Command) -> Result<(), MailError> {
        match command {
            Command::ClearCache => {
                if let Some(cache) = &self.cache
                    && let Err(error) = cache.clear()
                {
                    eprintln!("could not clear the mail cache: {error}");
                }
                self.synced.clear();
                self.list_folders()?;
                self.sync(&INBOX.into())?;
            }
            Command::Older(folder) => self.on_folder(&folder, |sync, session| {
                sync.older();
                sync.sync(session)
            })?,
            Command::Search { folder, words } => {
                self.on_folder(&folder, |sync, session| sync.search(session, &words))?
            }
            Command::Delete { folder, uid } => {
                self.on_folder(&folder, |sync, session| sync.delete(session, uid))?
            }
            Command::MoveTo {
                folder,
                uid,
                destination,
            } => self.on_folder(&folder, |sync, session| {
                sync.move_to(session, uid, &destination)
            })?,
            Command::Mark { folder, uid, mark } => {
                let mut session = self.session.take().ok_or_else(offline)?;
                let result = self.folder(&folder).mark(&mut session, uid, mark);
                self.session = Some(session);
                result?;
                self.show(&folder);
            }
            Command::Move { folder, uid, to } => {
                let destination = self.destination(to)?;
                let mut session = self.session.take().ok_or_else(offline)?;
                let result = self
                    .folder(&folder)
                    .move_to(&mut session, uid, &destination);
                self.session = Some(session);
                result?;
                self.show(&folder);
            }
            Command::Append { to, raw } => {
                let destination = self.destination(to)?;
                let session = self.session.as_mut().ok_or_else(offline)?;
                let flag = if to == Role::Drafts {
                    imap::Flag::Draft
                } else {
                    imap::Flag::Seen
                };
                session
                    .append(&destination, &raw)
                    .flag(flag)
                    .flag(imap::Flag::Seen)
                    .finish()?;
                let name: Arc<str> = destination.into();
                if self.synced.contains_key(&name) {
                    self.sync(&name)?;
                }
            }
            Command::Refresh | Command::Open(_) | Command::Stop => {}
        }
        Ok(())
    }
}

/// Connects with the stored password or token.
fn open(account: &Account, stored: &str) -> Result<ImapSession, MailError> {
    // Failing to renew a token is retried: it is usually the network.
    let secret = auth::secret(account, stored).map_err(MailError::Connection)?;
    imap::connect(&account.imap, &account.email, &secret)
}

fn offline() -> MailError {
    MailError::Connection("not connected".into())
}

fn role_from_code(code: u8) -> Option<Role> {
    [
        Role::Inbox,
        Role::Sent,
        Role::Drafts,
        Role::Archive,
        Role::Trash,
        Role::Junk,
    ]
    .into_iter()
    .find(|role| *role as u8 == code)
}

fn run(
    account: Account,
    source: Credentials,
    own_commands: mpsc::Sender<Command>,
    commands: Receiver<Command>,
    events: async_channel::Sender<Event>,
) {
    let mut worker = Worker {
        cache: Cache::for_account(&account),
        account,
        events,
        session: None,
        folders: Vec::new(),
        synced: HashMap::new(),
        open: None,
    };

    let (password, is_new) = match source {
        Credentials::New(password) => (password, true),
        Credentials::Stored => {
            worker.show_cached();
            match credentials::load(&worker.account) {
                Ok(password) => (password, false),
                Err(error) => {
                    worker.emit(Event::Failed(MailError::Keychain(error)));
                    return;
                }
            }
        }
    };

    // The first connection decides whether a sign-in worked, so it is not retried
    // for a new password.
    match open(&worker.account, &password) {
        Ok(session) => worker.session = Some(session),
        Err(error) => {
            let retry = !is_new && matches!(error, MailError::Connection(_));
            if !worker.emit(Event::Failed(error)) || !retry {
                return;
            }
        }
    }

    // A sign-in the user gave up on must not leave a password behind.
    if worker.events.is_closed() {
        return;
    }
    if is_new && let Err(error) = credentials::save(&worker.account, &password) {
        worker.emit(Event::Failed(MailError::Keychain(error)));
        return;
    }
    if worker.session.is_some() {
        if !worker.emit(Event::Connected) {
            return;
        }
        if let Err(error) = worker.list_folders() {
            worker.emit(Event::Failed(error));
        }
    }

    let _watcher = watcher::spawn(worker.account.clone(), password.clone(), own_commands);
    loop {
        let wait = match worker.refresh(&password) {
            Ok(()) => POLL_EVERY,
            Err(error) => {
                worker.session = None;
                let rejected = error == MailError::Rejected;
                if !worker.emit(Event::Failed(error)) || rejected {
                    return;
                }
                RETRY_AFTER
            }
        };

        // Serve commands until something asks for a new sync.
        loop {
            match commands.recv_timeout(wait) {
                Ok(Command::Refresh) | Err(RecvTimeoutError::Timeout) => break,
                Ok(Command::Open(name)) => {
                    worker.open = (&*name != INBOX).then(|| name.clone());
                    // The cache answers at once; the server follows.
                    if !worker.folder(&name).messages().is_empty() {
                        worker.show(&name);
                    }
                    break;
                }
                Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(command) => {
                    if let Err(error) = worker.apply(command) {
                        worker.emit(Event::Failed(error));
                        // Resync to undo what the interface assumed had worked.
                        break;
                    }
                }
            }
        }
    }
}
