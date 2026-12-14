mod composing;
mod organizing;

use std::{collections::HashSet, rc::Rc};

use gpui::{
    AppContext, Context, Entity, FocusHandle, Focusable, Subscription, Window, div, prelude::*,
};

use crate::{
    config::settings::Settings,
    i18n::t,
    mail::models::{AccountScope, MessageId, Role},
    state::{InboxStatus, MailState, Preferences, SignedIn, View},
    compose::Kind,
    ui::{
        actions::{
            ArchiveMessage, CloseReader, CopySelection, FocusSearch, Forward, MAIL_CONTEXT,
            NewMessage, ROOT_CONTEXT, Reply, ReplyAll, SelectNext, SelectPrevious, ToggleStarred,
            ToggleUnread, TrashMessage, ToggleExpanded, ToggleSidebar, ZoomIn,
            ZoomOut, ZoomReset,
        },
        components::{
            reveal::Reveal,
            sidebar::Sidebar,
            text_input::{TextInput, TextInputEvent},
        },
        format::mail_error,
        handler::Handler,
        theme::Theme,
        views::{
            composer::Composer,
            Inbox, MailboxSidebar, MessageList, OpenHandler, Reader, SettingsEvent, SettingsView,
            account_switcher::{AccountMenu, AccountPopover, AccountTrigger, PickHandler},
            message_list::Filter,
            onboarding::{LoginDismissed, LoginForm},
            reader::{
                AttachmentHandler, HtmlCache, MessageActions, PointerHandler, ViewControls,
            },
        },
    },
};

/// Window root: the sign-in screen, or the floating sidebar and the inbox panel.
///
/// `*_epoch` counters restart the open/close animation of the matching column: 0 means
/// "never toggled" (no animation on startup).
pub struct RootView {
    state: Entity<MailState>,
    login: Entity<LoginForm>,
    /// The sign-in screen was opened from the account menu.
    adding_account: bool,
    scope: AccountScope,
    view: View,
    account_menu_open: bool,
    account_menu_epoch: usize,
    /// Message highlighted in the list; `None` when the reader is closed.
    selected: Option<MessageId>,
    /// Message shown by the reader. Kept after closing so the content stays during the slide-out.
    reader_message: Option<MessageId>,
    reader_open: bool,
    reader_epoch: usize,
    sidebar_open: bool,
    sidebar_epoch: usize,
    focus_handle: FocusHandle,
    html_cache: HtmlCache,
    /// Messages whose remote images the user asked for, until the app closes.
    images_allowed: HashSet<MessageId>,
    settings: Option<(Entity<SettingsView>, Subscription)>,
    composer: Option<(Entity<Composer>, Subscription)>,
    search: Entity<TextInput>,
    filter: Filter,
    /// Messages picked for an action on several at once.
    checked: HashSet<MessageId>,
    /// Message whose context menu is open, and where.
    menu: Option<organizing::Menu>,
    /// The open message covers the list too.
    expanded: bool,
}

impl RootView {
    pub fn new(state: Entity<MailState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);

        let login = cx.new(|cx| LoginForm::new(state.clone(), window, cx));
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&state, window, |this, _, event: &SignedIn, window, cx| {
            this.switch_scope(AccountScope::Account(event.0), cx);
            this.leave_login(window, cx);
        })
        .detach();
        cx.subscribe_in(&login, window, |this, _, _: &LoginDismissed, window, cx| {
            this.leave_login(window, cx)
        })
        .detach();

        if state.read(cx).accounts().is_empty() {
            login.update(cx, |login, cx| login.reset(window, cx));
        }

        let search = cx.new(|cx| TextInput::new(t().search, 0, cx));
        cx.subscribe(&search, |this, _, event, cx| {
            if matches!(event, TextInputEvent::Changed) {
                this.checked.clear();
                cx.notify();
            }
        })
        .detach();

        Self {
            state,
            login,
            search,
            filter: Filter::All,
            checked: HashSet::new(),
            menu: None,
            adding_account: false,
            scope: AccountScope::All,
            view: View::Role(Role::Inbox),
            account_menu_open: false,
            account_menu_epoch: 0,
            selected: None,
            reader_message: None,
            reader_open: false,
            reader_epoch: 0,
            sidebar_open: true,
            sidebar_epoch: 0,
            focus_handle,
            html_cache: HtmlCache::default(),
            images_allowed: HashSet::new(),
            settings: None,
            composer: None,
            expanded: false,
        }
    }

    /// Opens a message picked from outside the window, such as from a notification.
    pub fn show_message(&mut self, id: MessageId, cx: &mut Context<Self>) {
        if self.state.read(cx).message(id).is_none() {
            return;
        }
        self.settings = None;
        self.switch_scope(AccountScope::Account(id.account), cx);
        self.open_view(View::Role(Role::Inbox), cx);
        self.open_message(id, cx);
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let settings = cx.new(|cx| SettingsView::new(state, cx));
        let subscription = cx.subscribe_in(&settings, window, Self::on_settings);
        self.settings = Some((settings, subscription));
        self.account_menu_open = false;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings = None;
        // A field inside may have had the focus.
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn on_settings(
        &mut self,
        _: &Entity<SettingsView>,
        event: &SettingsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SettingsEvent::Close => self.close_settings(window, cx),
            SettingsEvent::AddAccount => {
                self.close_settings(window, cx);
                self.add_account(window, cx);
            }
            SettingsEvent::RemoveAccount(id) => {
                self.close_settings(window, cx);
                self.sign_out(*id, window, cx);
            }
        }
    }

    fn open_view(&mut self, view: View, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.set_text("", cx));
        if self.view != view {
            self.view = view;
            self.checked.clear();
            self.close_reader(cx);
        }
        let (scope, view) = (self.scope, self.view.clone());
        self.state.update(cx, |state, _| state.open(scope, &view));
        cx.notify();
    }

    fn move_open_message(&mut self, to: Role, cx: &mut Context<Self>) {
        let Some(id) = self.reader_message else {
            return;
        };
        if self
            .state
            .update(cx, |state, cx| state.move_message(id, to, cx))
        {
            self.close_reader(cx);
        }
    }

    fn change_zoom(&mut self, change: fn(&mut Settings), cx: &mut Context<Self>) {
        Preferences::change(cx, change);
        cx.notify();
    }

    fn toggle_expanded(&mut self, cx: &mut Context<Self>) {
        self.expanded = !self.expanded;
        cx.notify();
    }

    fn add_account(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.account_menu_open = false;
        self.adding_account = true;
        self.login.update(cx, |login, cx| login.reset(window, cx));
        cx.notify();
    }

    /// Returns to the inbox, dropping whatever was typed.
    fn leave_login(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.adding_account = false;
        self.state.update(cx, |state, cx| state.cancel_sign_in(cx));
        self.login.update(cx, |login, cx| login.reset(window, cx));
        // The focused input is about to disappear, and shortcuts need a focus.
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn sign_out(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.switch_scope(AccountScope::All, cx);
        self.reader_message = None;
        self.images_allowed.retain(|message| message.account != id);
        self.html_cache = HtmlCache::default();
        self.state
            .update(cx, |state, cx| state.remove_account(id, cx));
        if self.state.read(cx).accounts().is_empty() {
            self.login.update(cx, |login, cx| login.reset(window, cx));
        }
    }

    fn open_message(&mut self, id: MessageId, cx: &mut Context<Self>) {
        self.selected = Some(id);
        self.reader_message = Some(id);
        if !self.reader_open {
            self.reader_open = true;
            self.reader_epoch += 1;
        }
        self.state.update(cx, |state, cx| state.mark_read(id, cx));
        cx.notify();
    }

    fn close_reader(&mut self, cx: &mut Context<Self>) {
        if self.reader_open {
            self.reader_open = false;
            self.selected = None;
            self.reader_epoch += 1;
            cx.notify();
        }
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        self.account_menu_open = false;
        self.sidebar_epoch += 1;
        cx.notify();
    }
}

impl RootView {
    fn toggle_account_menu(&mut self, cx: &mut Context<Self>) {
        self.account_menu_open = !self.account_menu_open;
        self.account_menu_epoch += 1;
        cx.notify();
    }

    fn close_account_menu(&mut self, cx: &mut Context<Self>) {
        self.account_menu_open = false;
        cx.notify();
    }

    fn switch_scope(&mut self, scope: AccountScope, cx: &mut Context<Self>) {
        if self.scope != scope {
            self.scope = scope;
            self.checked.clear();
            // The open message and a folder may not belong to the new context.
            self.close_reader(cx);
            if matches!(self.view, View::Custom { .. }) {
                self.view = View::Role(Role::Inbox);
            }
            let view = self.view.clone();
            self.state.update(cx, |state, _| state.open(scope, &view));
        }
        self.close_account_menu(cx);
    }

    /// Escape closes whatever is on top.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Escape from the search field clears it and returns to the list.
        if self.search.read(cx).focus_handle(cx).is_focused(window) {
            self.search.update(cx, |search, cx| search.set_text("", cx));
            window.focus(&self.focus_handle, cx);
            cx.notify();
        } else if self.menu.take().is_some() {
            cx.notify();
        } else if !self.checked.is_empty() {
            self.checked.clear();
            cx.notify();
        } else if let Some((composer, _)) = &self.composer {
            composer.clone().update(cx, |composer, cx| composer.close(cx));
        } else if self.adding_account {
            self.leave_login(window, cx);
        } else if self.settings.is_some() {
            self.close_settings(window, cx);
        } else if self.account_menu_open {
            self.close_account_menu(cx);
        } else {
            self.close_reader(cx);
        }
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (background, foreground) = (theme.background, theme.foreground);
        let root = div()
            .relative()
            .flex()
            .size_full()
            .bg(background)
            .text_color(foreground)
            .track_focus(&self.focus_handle)
            .key_context(if self.focus_handle.is_focused(window) {
                format!("{ROOT_CONTEXT} {MAIL_CONTEXT}")
            } else {
                ROOT_CONTEXT.to_string()
            }.as_str())
            .on_action(cx.listener(|this, _: &CloseReader, window, cx| this.dismiss(window, cx)));

        let accounts = self.state.read(cx).accounts().to_vec();
        if accounts.is_empty() || self.adding_account {
            return root.child(self.login.clone());
        }

        let view = cx.entity();
        let on_toggle_sidebar: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.toggle_sidebar(cx)))
        };
        let on_close: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.close_reader(cx)))
        };
        let on_toggle_menu: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.toggle_account_menu(cx)))
        };
        let on_dismiss_menu: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.close_account_menu(cx)))
        };
        let on_add_account: Handler = {
            let view = view.clone();
            Rc::new(move |window, cx| view.update(cx, |this, cx| this.add_account(window, cx)))
        };
        let on_pick: PickHandler = {
            let view = view.clone();
            Rc::new(move |scope, _, cx| view.update(cx, |this, cx| this.switch_scope(scope, cx)))
        };
        let on_refresh: Handler = {
            let (state, scope) = (self.state.clone(), self.scope);
            Rc::new(move |_, cx| state.update(cx, |state, cx| state.refresh(scope, cx)))
        };
        // Signing out needs to know which account is meant.
        let current = match self.scope {
            AccountScope::Account(id) => Some(id),
            AccountScope::All => (accounts.len() == 1).then(|| accounts[0].id),
        };
        let on_sign_out: Option<Handler> = current.map(|id| {
            let view = view.clone();
            Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |this, cx| this.sign_out(id, window, cx))
            }) as Handler
        });

        let on_open: OpenHandler = {
            let view = view.clone();
            Rc::new(move |target, _, cx| view.update(cx, |this, cx| this.open_view(target, cx)))
        };

        let state = self.state.read(cx);
        let messages = self.listed(cx);
        let notice = match state.status(self.scope, &self.view) {
            InboxStatus::Syncing => Some(t().syncing),
            InboxStatus::Failed(error) => Some(mail_error(&error)),
            InboxStatus::Ready => None,
        };
        let inbox_unread = state.inbox_unread(self.scope) as u32;
        let folders = state.custom_folders(self.scope);
        let title = match &self.view {
            View::Role(Role::Inbox) => t().inbox.to_string(),
            View::Role(Role::Sent) => t().sent.to_string(),
            View::Role(Role::Drafts) => t().drafts.to_string(),
            View::Role(Role::Archive) => t().archive.to_string(),
            View::Role(Role::Junk) => t().spam.to_string(),
            View::Role(Role::Trash) => t().trash.to_string(),
            View::Starred => t().starred.to_string(),
            View::Custom { account, name } => folders
                .iter()
                .find(|(id, f)| id == account && f.name == **name)
                .map_or_else(|| name.to_string(), |(_, f)| f.label.clone()),
        };
        let reader_message = self.reader_message.and_then(|id| state.message(id));
        let message_action = |role: Role| -> Handler {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.move_open_message(role, cx)))
        };
        let answer = |kind: Kind| -> Handler {
            let view = view.clone();
            Rc::new(move |window, cx| view.update(cx, |this, cx| this.answer(kind, window, cx)))
        };
        let actions = MessageActions {
            on_reply: answer(Kind::Reply),
            on_more: {
                let view = view.clone();
                Rc::new(move |window, cx| {
                    view.update(cx, |this, cx| {
                        if let Some(id) = this.reader_message {
                            let at = window.mouse_position();
                            this.open_menu(id, at, cx);
                        }
                    })
                })
            },
            on_reply_all: answer(Kind::ReplyAll),
            on_forward: answer(Kind::Forward),
            starred: reader_message.as_ref().is_some_and(|m| m.flagged),
            on_archive: message_action(Role::Archive),
            on_trash: message_action(Role::Trash),
            on_star: {
                let (mail, id) = (self.state.clone(), self.reader_message);
                Rc::new(move |_, cx| {
                    if let Some(id) = id {
                        mail.update(cx, |state, cx| state.toggle_star(id, cx));
                    }
                })
            },
        };
        let on_pointer: PointerHandler = {
            let view = view.clone();
            Rc::new(move |pointer, _, cx| view.read(cx).html_cache.pointer(pointer))
        };

        let zoom_action = |change: fn(&mut Settings)| -> Handler {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.change_zoom(change, cx)))
        };
        let expanded = self.expanded && self.reader_open;
        let controls = ViewControls {
            zoom: Preferences::get(cx).zoom,
            expanded,
            on_zoom_in: zoom_action(Settings::zoom_in),
            on_zoom_out: zoom_action(Settings::zoom_out),
            on_zoom_reset: zoom_action(|settings| settings.zoom = 1.0),
            on_toggle_expanded: {
                let view = view.clone();
                Rc::new(move |_, cx| view.update(cx, |this, cx| this.toggle_expanded(cx)))
            },
        };

        // Reader width is the room left once the list has its minimum width.
        // Window padding, sidebar gap and the inbox panel border.
        let spacing = 8.0 * 2.0 + 8.0 + 2.0;
        let viewport = f32::from(window.viewport_size().width);
        let reader_width = if expanded {
            // The whole inbox panel; the sidebar and its gap only when shown.
            let sidebar = if self.sidebar_open {
                Sidebar::WIDTH + 8.0
            } else {
                0.0
            };
            viewport - (8.0 * 2.0 + 2.0) - sidebar
        } else {
            (viewport - spacing - Sidebar::WIDTH - MessageList::MIN_WIDTH).max(320.0)
        };

        let on_attachment: AttachmentHandler = {
            let view = cx.entity();
            Rc::new(move |index, _, cx| {
                view.update(cx, |this, cx| this.open_attachment(index, cx))
            })
        };
        let toast = self.outbox_toast(cx);
        let message_menu = self.message_menu(cx);
        let composer = self.composer.as_ref().map(|(composer, _)| composer.clone());

        let props = self.list_props(
            title,
            messages,
            notice,
            (!self.sidebar_open).then(|| on_toggle_sidebar.clone()),
            on_refresh,
            cx,
        );
        let list = MessageList::new(props);

        let remote = reader_message.as_ref().filter(|message| {
            message
                .html
                .as_deref()
                .is_some_and(|html| html.contains("https://"))
        });
        let always_images = Preferences::get(cx).load_images;
        let load_images =
            remote.is_some_and(|m| always_images || self.images_allowed.contains(&m.id));
        let on_load_images: Option<Handler> = remote.filter(|_| !load_images).map(|message| {
            let (view, id) = (cx.entity(), message.id);
            Rc::new(move |_: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |this, cx| {
                    this.images_allowed.insert(id);
                    cx.notify();
                })
            }) as Handler
        });

        let zoom = Preferences::get(cx).zoom;
        let html = self.html_cache.get(
            reader_message.as_deref(),
            Reader::body_width(reader_width),
            load_images,
            zoom,
            |view: &mut Self| &mut view.html_cache,
            window,
            cx,
        );

        let hovered_link = self.html_cache.hovered_link().map(str::to_string);

        let on_open_settings: Handler = {
            let view = cx.entity();
            Rc::new(move |window, cx| view.update(cx, |this, cx| this.open_settings(window, cx)))
        };
        let settings = self.settings.as_ref().map(|(settings, _)| settings.clone());
        let account_menu = self.account_menu_open.then(|| {
            AccountPopover::new(
                AccountMenu::new(
                    accounts.clone(),
                    self.scope,
                    on_pick,
                    on_add_account,
                    on_open_settings,
                )
                .on_sign_out(on_sign_out),
                self.account_menu_epoch,
                on_dismiss_menu,
            )
        });
        let account_trigger = AccountTrigger::new(
            &accounts,
            self.scope,
            self.account_menu_open,
            on_toggle_menu,
        );

        root.p_2()
            .on_action(cx.listener(|this, _: &CopySelection, _, _| this.html_cache.copy()))
            .on_action(cx.listener(|this, _: &ToggleExpanded, _, cx| this.toggle_expanded(cx)))
            .on_action(
                cx.listener(|this, _: &ZoomIn, _, cx| this.change_zoom(Settings::zoom_in, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ZoomOut, _, cx| this.change_zoom(Settings::zoom_out, cx)),
            )
            .on_action(cx.listener(|this, _: &ZoomReset, _, cx| {
                this.change_zoom(|settings| settings.zoom = 1.0, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.step(1, cx)))
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &ArchiveMessage, _, cx| this.archive(None, cx)))
            .on_action(cx.listener(|this, _: &TrashMessage, _, cx| this.trash(None, cx)))
            .on_action(cx.listener(|this, _: &ToggleUnread, _, cx| this.toggle_unread(cx)))
            .on_action(cx.listener(|this, _: &ToggleStarred, _, cx| this.toggle_starred(cx)))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                let search = this.search.read(cx).focus_handle(cx);
                window.focus(&search, cx);
            }))
            .on_action(
                cx.listener(|this, _: &NewMessage, window, cx| this.new_message(window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &Reply, window, cx| this.answer(Kind::Reply, window, cx)),
            )
            .on_action(cx.listener(|this, _: &ReplyAll, window, cx| {
                this.answer(Kind::ReplyAll, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Forward, window, cx| {
                this.answer(Kind::Forward, window, cx)
            }))
            .child(
                Reveal::new(
                    "sidebar",
                    self.sidebar_open,
                    self.sidebar_epoch,
                    Sidebar::WIDTH,
                )
                .gap_after()
                .child(MailboxSidebar::new(
                    on_toggle_sidebar.clone(),
                    on_open,
                    self.view.clone(),
                    inbox_unread,
                    folders,
                    account_trigger,
                )),
            )
            .child(
                Inbox::new(
                    list,
                    Reader::new(
                        reader_message,
                        reader_width,
                        on_close,
                        controls,
                        actions,
                        on_pointer,
                    )
                    .hovered_link(hovered_link)
                    .on_show_sidebar(
                        (expanded && !self.sidebar_open).then(|| on_toggle_sidebar.clone()),
                    )
                    .html(html)
                    .on_attachment(on_attachment)
                    .on_load_images(on_load_images),
                    self.reader_open,
                    self.reader_epoch,
                    reader_width,
                )
                .expanded(expanded),
            )
            .children(account_menu)
            .children(settings)
            .children(message_menu)
            .children(composer)
            .children(toast)
    }
}
