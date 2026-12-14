//! The list's contents, picking messages and doing things with them.

use std::{rc::Rc, sync::Arc};

use gpui::{Context, Modifiers, Pixels, Point, Window};

use super::RootView;
use crate::{
    compose::Kind,
    i18n::t,
    mail::models::{Message, MessageId, Role},
    search::Query,
    ui::{
        handler::Handler,
        icons::Icon,
        views::{
            message_list::{BulkActions, ListProps},
            message_menu::{Entry, MessageMenu},
        },
    },
};

/// An open context menu.
pub(super) struct Menu {
    target: MessageId,
    at: Point<Pixels>,
    page: Page,
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Actions,
    Folders,
    /// Asking before deleting for good.
    ConfirmDelete,
}

impl RootView {
    fn query(&self, cx: &Context<Self>) -> Query {
        Query::parse(self.search.read(cx).text())
    }

    /// The messages on screen: search results, or the view, narrowed by the filter.
    pub(super) fn listed(&self, cx: &Context<Self>) -> Vec<Arc<Message>> {
        let query = self.query(cx);
        let state = self.state.read(cx);
        let messages = if query.is_empty() {
            state.messages(self.scope, &self.view)
        } else {
            let mut found = state.everything(self.scope);
            found.retain(|message| query.matches(message));
            found
        };
        messages
            .into_iter()
            // The open message stays listed after being read.
            .filter(|m| self.selected == Some(m.id) || self.filter.keeps(m))
            .collect()
    }

    pub(super) fn list_props(
        &self,
        title: String,
        messages: Vec<Arc<Message>>,
        notice: Option<&'static str>,
        on_show_sidebar: Option<Handler>,
        on_refresh: Handler,
        cx: &mut Context<Self>,
    ) -> ListProps {
        let view = cx.entity();
        let handler = |action: fn(&mut Self, &mut Window, &mut Context<Self>)| -> Handler {
            let view = view.clone();
            Rc::new(move |window, cx| view.update(cx, |this, cx| action(this, window, cx)))
        };
        let searching = !self.query(cx).is_empty();
        let words = Query::server_words(self.search.read(cx).text());
        let more: Option<(&'static str, Handler)> = if !searching {
            Some((
                t().load_older,
                handler(|this, _, cx| {
                    let (scope, view) = (this.scope, this.view.clone());
                    this.state
                        .update(cx, |state, _| state.load_older(scope, &view));
                }),
            ))
        } else if !words.is_empty() {
            Some((
                t().search_server,
                handler(|this, _, cx| {
                    let words = Query::server_words(this.search.read(cx).text());
                    let (scope, view) = (this.scope, this.view.clone());
                    this.state
                        .update(cx, |state, _| state.search_server(scope, &view, &words));
                }),
            ))
        } else {
            None
        };
        let bulk = (!self.checked.is_empty()).then(|| BulkActions {
            count: self.checked.len(),
            on_archive: handler(|this, _, cx| this.archive(None, cx)),
            on_trash: handler(|this, _, cx| this.trash(None, cx)),
            on_read: handler(|this, _, cx| this.set_read(None, true, cx)),
            on_unread: handler(|this, _, cx| this.set_read(None, false, cx)),
            on_star: handler(|this, _, cx| this.toggle_starred(cx)),
            on_clear: handler(|this, _, cx| {
                this.checked.clear();
                cx.notify();
            }),
        });
        let unread = messages.iter().any(|message| message.unread);
        ListProps {
            title: if searching {
                t().search_results.to_string()
            } else {
                title
            },
            messages,
            selected: self.selected,
            checked: self.checked.clone(),
            notice,
            search: self.search.clone(),
            filter: self.filter,
            on_filter: {
                let view = view.clone();
                Rc::new(move |filter, _, cx| {
                    view.update(cx, |this, cx| {
                        this.filter = filter;
                        this.checked.clear();
                        cx.notify();
                    })
                })
            },
            on_select: {
                let view = view.clone();
                Rc::new(move |id, modifiers, window, cx| {
                    view.update(cx, |this, cx| this.pick(id, modifiers, window, cx))
                })
            },
            on_menu: {
                let view = view.clone();
                Rc::new(move |id, at, _, cx| {
                    view.update(cx, |this, cx| this.open_menu(id, at, cx))
                })
            },
            on_refresh,
            on_read_all: unread.then(|| {
                handler(|this, _, cx| {
                    let ids: Vec<_> = this
                        .listed(cx)
                        .iter()
                        .filter(|m| m.unread)
                        .map(|m| m.id)
                        .collect();
                    this.state.update(cx, |state, cx| {
                        for id in ids {
                            state.set_read(id, true, cx);
                        }
                    });
                })
            }),
            on_compose: handler(|this, window, cx| this.new_message(window, cx)),
            bulk,
            more,
            on_show_sidebar,
        }
    }

    /// A click: Cmd/Ctrl adds to the selection, Shift takes the range.
    fn pick(
        &mut self,
        id: MessageId,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        if modifiers.secondary(cx) {
            if self.checked.is_empty()
                && let Some(open) = self.selected
            {
                self.checked.insert(open);
            }
            if !self.checked.remove(&id) {
                self.checked.insert(id);
            }
        } else if modifiers.shift {
            let ids: Vec<_> = self.listed(cx).iter().map(|m| m.id).collect();
            let position = |wanted: MessageId| ids.iter().position(|id| *id == wanted);
            if let (Some(from), Some(to)) = (self.selected.and_then(position), position(id)) {
                self.checked.extend(&ids[from.min(to)..=from.max(to)]);
            }
        } else {
            self.checked.clear();
            self.open_message(id, cx);
        }
        cx.notify();
    }

    /// Opens the message `by` rows away from the open one.
    pub(super) fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let ids: Vec<_> = self.listed(cx).iter().map(|m| m.id).collect();
        let next = match self.selected.and_then(|id| ids.iter().position(|i| *i == id)) {
            Some(at) => at.saturating_add_signed(by).min(ids.len().saturating_sub(1)),
            None => 0,
        };
        if let Some(id) = ids.get(next) {
            self.open_message(*id, cx);
        }
    }

    /// What an action applies to: the picked messages if the target is one of them,
    /// else the target, else the open message.
    fn targets(&self, target: Option<MessageId>) -> Vec<MessageId> {
        match target {
            Some(id) if !self.checked.contains(&id) => vec![id],
            _ if !self.checked.is_empty() => self.checked.iter().copied().collect(),
            _ => self
                .reader_message
                .filter(|_| self.reader_open)
                .into_iter()
                .collect(),
        }
    }

    /// After messages leave the list.
    fn forget(&mut self, ids: &[MessageId], cx: &mut Context<Self>) {
        for id in ids {
            self.checked.remove(id);
        }
        if self.reader_message.is_some_and(|open| ids.contains(&open)) {
            self.close_reader(cx);
        }
        self.menu = None;
        cx.notify();
    }

    fn move_to_role(&mut self, target: Option<MessageId>, role: Role, cx: &mut Context<Self>) {
        let targets = self.targets(target);
        let moved: Vec<_> = self.state.update(cx, |state, cx| {
            targets
                .into_iter()
                .filter(|id| state.move_message(*id, role, cx))
                .collect()
        });
        self.forget(&moved, cx);
    }

    pub(super) fn archive(&mut self, target: Option<MessageId>, cx: &mut Context<Self>) {
        self.move_to_role(target, Role::Archive, cx);
    }

    pub(super) fn trash(&mut self, target: Option<MessageId>, cx: &mut Context<Self>) {
        self.move_to_role(target, Role::Trash, cx);
    }

    fn set_read(&mut self, target: Option<MessageId>, read: bool, cx: &mut Context<Self>) {
        let targets = self.targets(target);
        self.state.update(cx, |state, cx| {
            for id in targets {
                state.set_read(id, read, cx);
            }
        });
        self.menu = None;
        cx.notify();
    }

    pub(super) fn toggle_unread(&mut self, cx: &mut Context<Self>) {
        let state = self.state.read(cx);
        let read = self
            .targets(None)
            .iter()
            .any(|id| state.message(*id).is_some_and(|m| m.unread));
        self.set_read(None, read, cx);
    }

    pub(super) fn toggle_starred(&mut self, cx: &mut Context<Self>) {
        let targets = self.targets(None);
        self.state.update(cx, |state, cx| {
            let star = targets
                .iter()
                .any(|id| state.message(*id).is_some_and(|m| !m.flagged));
            for id in targets {
                state.set_starred(id, star, cx);
            }
        });
    }

    pub(super) fn open_menu(&mut self, target: MessageId, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some(Menu {
            target,
            at,
            page: Page::Actions,
        });
        cx.notify();
    }

    fn turn_menu(&mut self, page: Page, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.menu {
            menu.page = page;
            cx.notify();
        }
    }

    pub(super) fn message_menu(&self, cx: &mut Context<Self>) -> Option<MessageMenu> {
        let menu = self.menu.as_ref()?;
        let state = self.state.read(cx);
        let message = state.message(menu.target)?;
        let role = state.role_of(&message);
        let strings = t();
        let id = menu.target;
        let view = cx.entity();
        let item = |icon: Icon,
                    label: &str,
                    action: Rc<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)>|
         -> Entry {
            let view = view.clone();
            Entry::Item(
                icon,
                label.to_string().into(),
                Rc::new(move |window, cx| view.update(cx, |this, cx| action(this, window, cx))),
            )
        };
        let answer = |kind: Kind| -> Rc<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)> {
            Rc::new(move |this, window, cx| {
                this.menu = None;
                this.open_message(id, cx);
                this.answer(kind, window, cx);
            })
        };

        let entries = match menu.page {
            Page::Actions => {
                let mut entries = vec![
                    item(Icon::Reply, strings.reply, answer(Kind::Reply)),
                    item(Icon::ReplyAll, strings.reply_all, answer(Kind::ReplyAll)),
                    item(Icon::Forward, strings.forward, answer(Kind::Forward)),
                    Entry::Separator,
                ];
                let unread = message.unread;
                entries.push(item(
                    if unread { Icon::MailOpen } else { Icon::Mail },
                    if unread { strings.mark_read } else { strings.mark_unread },
                    Rc::new(move |this, _, cx| this.set_read(Some(id), unread, cx)),
                ));
                let flagged = message.flagged;
                entries.push(item(
                    Icon::Star,
                    if flagged { strings.unstar } else { strings.star },
                    Rc::new(move |this, _, cx| {
                        let targets = this.targets(Some(id));
                        this.state.update(cx, |state, cx| {
                            for id in targets {
                                state.set_starred(id, !flagged, cx);
                            }
                        });
                        this.menu = None;
                        cx.notify();
                    }),
                ));
                entries.push(Entry::Separator);
                if role != Some(Role::Archive) {
                    entries.push(item(
                        Icon::Archive,
                        strings.archive_action,
                        Rc::new(move |this, _, cx| this.archive(Some(id), cx)),
                    ));
                }
                let (spam_label, spam_role) = if role == Some(Role::Junk) {
                    (strings.not_spam, Role::Inbox)
                } else {
                    (strings.mark_spam, Role::Junk)
                };
                entries.push(item(
                    Icon::Ban,
                    spam_label,
                    Rc::new(move |this, _, cx| this.move_to_role(Some(id), spam_role, cx)),
                ));
                if let Some(target) = message.unsubscribe.clone() {
                    entries.push(item(
                        Icon::MailMinus,
                        strings.unsubscribe,
                        Rc::new(move |this, window, cx| {
                            this.menu = None;
                            this.unsubscribe(id.account, &target, window, cx);
                        }),
                    ));
                }
                entries.push(item(
                    Icon::Folder,
                    strings.move_to,
                    Rc::new(|this, _, cx| this.turn_menu(Page::Folders, cx)),
                ));
                entries.push(if role == Some(Role::Trash) {
                    item(
                        Icon::Trash,
                        strings.delete_forever,
                        Rc::new(|this, _, cx| this.turn_menu(Page::ConfirmDelete, cx)),
                    )
                } else {
                    item(
                        Icon::Trash,
                        strings.trash_action,
                        Rc::new(move |this, _, cx| this.trash(Some(id), cx)),
                    )
                });
                entries
            }
            Page::Folders => state
                .folders(id.account)
                .into_iter()
                .filter(|folder| folder.name != *message.folder)
                .map(|folder| {
                    let destination = folder.name.clone();
                    item(
                        Icon::Folder,
                        &folder.label,
                        Rc::new(move |this, _, cx| {
                            // Folders belong to one account.
                            let mut targets = this.targets(Some(id));
                            targets.retain(|target| target.account == id.account);
                            this.state.update(cx, |state, cx| {
                                for target in &targets {
                                    state.move_to_folder(*target, destination.clone(), cx);
                                }
                            });
                            this.forget(&targets, cx);
                        }),
                    )
                })
                .collect(),
            Page::ConfirmDelete => vec![item(
                Icon::Trash,
                strings.confirm_delete,
                Rc::new(move |this, _, cx| {
                    let targets = this.targets(Some(id));
                    let deleted: Vec<_> = this.state.update(cx, |state, cx| {
                        targets
                            .into_iter()
                            .filter(|target| {
                                // Only what is in a Trash folder.
                                let trashed = state.message(*target).is_some_and(|m| {
                                    state.role_of(&m) == Some(Role::Trash)
                                });
                                if trashed {
                                    state.delete_forever(*target, cx);
                                }
                                trashed
                            })
                            .collect()
                    });
                    this.forget(&deleted, cx);
                }),
            )],
        };

        let at = menu.at;
        let dismiss: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| {
                view.update(cx, |this, cx| {
                    this.menu = None;
                    cx.notify();
                })
            })
        };
        Some(MessageMenu::new(at, entries, dismiss))
    }
}
