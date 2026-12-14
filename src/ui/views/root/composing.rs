//! Writing, answering and sending from the window.

use std::rc::Rc;

use gpui::{AppContext, Context, Entity, Window};

use super::RootView;
use crate::{
    compose::{Draft, Kind, Quoting},
    i18n::t,
    mail::{models::AccountScope, parser, smtp::SendError},
    state::Outbox,
    storage::{cache::Cache, downloads},
    ui::{
        format,
        handler::Handler,
        views::{
            composer::{Composer, ComposerEvent},
            outbox_toast::OutboxToast,
        },
    },
};

impl RootView {
    pub(super) fn compose(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        // One message at a time.
        if self.composer.is_some() {
            return;
        }
        let accounts = self.state.read(cx).accounts().to_vec();
        let contacts = self.state.read(cx).contacts();
        let composer = cx.new(|cx| Composer::new(draft, accounts, contacts, window, cx));
        let subscription = cx.subscribe_in(&composer, window, Self::on_composer);
        self.composer = Some((composer, subscription));
        self.account_menu_open = false;
        cx.notify();
    }

    pub(super) fn new_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.read(cx);
        let account = match self.scope {
            AccountScope::Account(id) => state.account(id),
            AccountScope::All => state.accounts().first(),
        };
        if let Some(account) = account {
            let draft = Draft::new(account.id, &account.signature);
            self.compose(draft, window, cx);
        }
    }

    pub(super) fn answer(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.read(cx);
        let Some(message) = self
            .reader_message
            .filter(|_| self.reader_open)
            .and_then(|id| state.message(id))
        else {
            return;
        };
        let Some(account) = state.account(message.id.account) else {
            return;
        };
        let strings = t();
        let words = Quoting {
            wrote: strings.quote_wrote,
            forwarded: strings.quote_forwarded,
            from: strings.quote_from,
            date: strings.quote_date,
            subject: strings.quote_subject,
            to: strings.quote_to,
        };
        let draft = Draft::answering(
            kind,
            &message,
            &account.email,
            &account.signature,
            &format::received(message.received),
            &words,
        );
        self.compose(draft, window, cx);
    }

    pub(super) fn on_composer(
        &mut self,
        composer: &Entity<Composer>,
        event: &ComposerEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ComposerEvent::Send(draft) => {
                let strings = t();
                let problem = if !self.state.read(cx).can_send() {
                    Some(strings.sending.to_string())
                } else {
                    self.state
                        .update(cx, |state, cx| state.send(draft.clone(), cx))
                        .err()
                        .map(|error| match error {
                            SendError::NoRecipient => strings.no_recipient.to_string(),
                            SendError::BadAddress(address) => {
                                format!("{} {address}", strings.bad_address)
                            }
                            SendError::Server(error) => error,
                        })
                };
                if let Some(problem) = problem {
                    composer.update(cx, |composer, cx| composer.show_problem(problem, cx));
                    return;
                }
            }
            ComposerEvent::Save(draft) => {
                self.state.update(cx, |state, _| state.save_draft(draft));
            }
            ComposerEvent::Discard => {}
        }
        self.composer = None;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(super) fn open_attachment(&mut self, index: usize, cx: &mut Context<Self>) {
        let state = self.state.read(cx);
        let Some(message) = self.reader_message.and_then(|id| state.message(id)) else {
            return;
        };
        let Some(cache) = state.account(message.id.account).and_then(Cache::for_account) else {
            return;
        };
        let Some(name) = message.attachments.get(index).map(|a| a.name.clone()) else {
            return;
        };
        let saved = cx.background_spawn(async move {
            let raw = cache.message(&message.folder, message.id.uid)?;
            let bytes = parser::attachment(&raw, index)?;
            downloads::save(&name, &bytes)
                .inspect_err(|error| eprintln!("could not save the attachment: {error}"))
                .ok()
        });
        // Shown in its folder rather than opened: the file comes from a stranger.
        cx.spawn(async move |_, cx| {
            if let Some(path) = saved.await {
                cx.update(|cx| cx.reveal_path(&path));
            }
        })
        .detach();
    }

    pub(super) fn outbox_toast(&self, cx: &mut Context<Self>) -> Option<OutboxToast> {
        let strings = t();
        let recall: Handler = {
            let view = cx.entity();
            Rc::new(move |window, cx| {
                view.update(cx, |this, cx| {
                    if this.composer.is_some() {
                        return;
                    }
                    if let Some(draft) = this.state.update(cx, |state, cx| state.recall(cx)) {
                        this.compose(draft, window, cx);
                    }
                })
            })
        };
        Some(match self.state.read(cx).outbox() {
            Outbox::Empty => return None,
            Outbox::Waiting(..) => {
                OutboxToast::new(strings.sending).action(strings.undo, recall)
            }
            Outbox::Sending => OutboxToast::new(strings.sending),
            Outbox::Sent => OutboxToast::new(strings.sent_notice),
            Outbox::Failed(_, error) => {
                let detail = match error {
                    SendError::Server(error) | SendError::BadAddress(error) => error.as_str(),
                    SendError::NoRecipient => strings.no_recipient,
                };
                OutboxToast::new(format!("{} {detail}", strings.send_failed))
                    .action(strings.edit, recall)
            }
        })
    }

    /// Follows a `List-Unsubscribe` address: a web page, or a message to send.
    pub(super) fn unsubscribe(
        &mut self,
        account: u32,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(address) = target.strip_prefix("mailto:") else {
            cx.open_url(target);
            return;
        };
        let (to, query) = address.split_once('?').unwrap_or((address, ""));
        let mut draft = Draft::new(account, "");
        draft.to = to.to_string();
        draft.subject = query
            .split('&')
            .find_map(|pair| pair.strip_prefix("subject="))
            .unwrap_or("unsubscribe")
            .replace("%20", " ");
        // Shown rather than sent, so nothing leaves without a click.
        self.compose(draft, window, cx);
    }
}
