//! Editing accounts: identity and servers, and what is added to new messages.

use std::rc::Rc;

use gpui::{AnyElement, App, AppContext, Context, Entity, Window, div, prelude::*, px};

use super::{
    SettingsEvent, SettingsView,
    widgets::{block, choice, field, group, group_with, header_action, note, row},
};
use crate::{
    i18n::t,
    config::oauth_apps::{self, OauthApps},
    mail::models::{Account, ImapSettings, SmtpSettings},
    state::Preferences,
    ui::{
        components::{button::Button, text_input::TextInput},
        handler::Handler,
        icons::Icon,
        theme::Theme,
    },
};

pub(super) struct AccountForm {
    account: Account,
    name: Entity<TextInput>,
    imap_host: Entity<TextInput>,
    imap_port: Entity<TextInput>,
    smtp_host: Entity<TextInput>,
    smtp_port: Entity<TextInput>,
    signature: Entity<TextInput>,
    saved: bool,
    problem: Option<&'static str>,
    confirm_removal: bool,
}

impl AccountForm {
    pub(super) fn new(account: Account, cx: &mut Context<SettingsView>) -> Self {
        let mut field = |text: String, multiline: bool| {
            cx.new(|cx| {
                let mut input = TextInput::new("", 0, cx);
                if multiline {
                    input = input.multiline();
                }
                input.set_text(text, cx);
                input
            })
        };
        let smtp = account.smtp();
        Self {
            name: field(account.name.clone(), false),
            imap_host: field(account.imap.host.clone(), false),
            imap_port: field(account.imap.port.to_string(), false),
            smtp_host: field(smtp.host, false),
            smtp_port: field(smtp.port.to_string(), false),
            signature: field(account.signature.clone(), true),
            account,
            saved: false,
            problem: None,
            confirm_removal: false,
        }
    }

    /// The account as typed, or what is wrong with it.
    fn read(&self, cx: &App) -> Result<Account, &'static str> {
        let read = |input: &Entity<TextInput>| input.read(cx).text().trim().to_string();
        let port = |input: &Entity<TextInput>| {
            read(input)
                .parse::<u16>()
                .ok()
                .filter(|port| *port != 0)
                .ok_or(t().invalid_port)
        };
        let (imap, smtp) = (read(&self.imap_host), read(&self.smtp_host));
        if imap.is_empty() || smtp.is_empty() {
            return Err(t().missing_fields);
        }
        Ok(Account {
            name: read(&self.name),
            imap: ImapSettings {
                host: imap,
                port: port(&self.imap_port)?,
            },
            smtp: Some(SmtpSettings {
                host: smtp,
                port: port(&self.smtp_port)?,
            }),
            signature: self.signature.read(cx).text().to_string(),
            ..self.account.clone()
        })
    }
}

/// The client identifiers, edited together.
pub(super) struct ClientIds {
    google_id: Entity<TextInput>,
    google_secret: Entity<TextInput>,
    microsoft_id: Entity<TextInput>,
    saved: bool,
}

impl ClientIds {
    pub(super) fn new(cx: &mut Context<SettingsView>) -> Self {
        let apps = oauth_apps::load();
        let mut field = |text: String, masked: bool| {
            cx.new(|cx| {
                let mut input = TextInput::new("", 0, cx);
                if masked {
                    input = input.masked();
                }
                input.set_text(text, cx);
                input
            })
        };
        Self {
            google_id: field(apps.google_id, false),
            google_secret: field(apps.google_secret, true),
            microsoft_id: field(apps.microsoft_id, false),
            saved: false,
        }
    }
}

impl SettingsView {
    fn save_client_ids(&mut self, cx: &mut Context<Self>) {
        let Some(ids) = &mut self.client_ids else {
            return;
        };
        let read = |input: &Entity<TextInput>| input.read(cx).text().trim().to_string();
        let apps = OauthApps {
            google_id: read(&ids.google_id),
            google_secret: read(&ids.google_secret),
            microsoft_id: read(&ids.microsoft_id),
        };
        match oauth_apps::save(&apps) {
            Ok(()) => ids.saved = true,
            Err(error) => eprintln!("could not save the client ids: {error}"),
        }
        cx.notify();
    }

    fn client_id_group(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ids = self.client_ids.as_ref()?;
        let strings = t();
        let muted = cx.global::<Theme>().muted_foreground;
        let view = cx.entity();
        let save: Handler = Rc::new(move |_: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| this.save_client_ids(cx))
        });
        Some(group(
            strings.oauth_setup,
            vec![
                note(strings.oauth_setup_hint, cx),
                block(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(field(strings.google_client_id, ids.google_id.clone(), cx))
                        .child(field(
                            strings.google_client_secret,
                            ids.google_secret.clone(),
                            cx,
                        ))
                        .child(field(
                            strings.microsoft_client_id,
                            ids.microsoft_id.clone(),
                            cx,
                        )),
                ),
                block(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap_3()
                        .children(ids.saved.then(|| {
                            div()
                                .text_size(px(12.))
                                .text_color(muted)
                                .child(strings.saved)
                        }))
                        .child(Button::new(strings.save, save).id("save-client-ids")),
                ),
            ],
            cx,
        ))
    }

    fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &mut self.form else { return };
        match form.read(cx) {
            Ok(account) => {
                form.account = account.clone();
                (form.saved, form.problem) = (true, None);
                self.state
                    .update(cx, |state, cx| state.update_account(account, cx));
            }
            Err(problem) => (form.saved, form.problem) = (false, Some(problem)),
        }
        cx.notify();
    }

    /// The accounts, as chips picking the one being edited.
    fn picker(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.form.as_ref().map(|form| form.account.id);
        let view = cx.entity();
        let options = self
            .state
            .read(cx)
            .accounts()
            .iter()
            .map(|account| {
                let (id, view) = (account.id, view.clone());
                let pick: Handler = Rc::new(move |_: &mut Window, cx: &mut App| {
                    view.update(cx, |this, cx| this.edit(id, cx))
                });
                (account.email.clone().into(), current == Some(id), pick)
            })
            .collect();
        choice("account", options, cx).into_any_element()
    }

    fn save_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.global::<Theme>();
        let (muted, accent) = (theme.muted_foreground, theme.accent);
        let view = cx.entity();
        let save: Handler = Rc::new(move |_: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| this.save_form(cx))
        });
        let status = self.form.as_ref().and_then(|form| {
            form.problem
                .map(|problem| (problem, accent))
                .or_else(|| form.saved.then(|| (t().saved, muted)))
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .gap_3()
            .children(
                status.map(|(text, color)| {
                    div().text_size(px(12.)).text_color(color).child(text)
                }),
            )
            .child(Button::new(t().save, save).primary())
            .into_any_element()
    }

    pub(super) fn accounts(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let strings = t();
        let view = cx.entity();
        let add: Handler = {
            let view = view.clone();
            Rc::new(move |_: &mut Window, cx: &mut App| {
                view.update(cx, |_, cx| cx.emit(SettingsEvent::AddAccount))
            })
        };
        let add = header_action("add-account", Icon::Plus, strings.add_account, add, cx);
        let mut groups = vec![group_with(
            strings.choose_account,
            Some(add),
            vec![block(self.picker(cx))],
            cx,
        )];

        if let Some(form) = &self.form {
            let server = |label, host: &Entity<TextInput>, port: &Entity<TextInput>| {
                block(
                    div()
                        .flex()
                        .gap_2()
                        .child(field(label, host.clone(), cx).flex_1().min_w_0())
                        .child(field(strings.port, port.clone(), cx).w(px(88.))),
                )
            };
            groups.push(group(
                strings.group_identity,
                vec![block(field(strings.name, form.name.clone(), cx))],
                cx,
            ));
            groups.push(group(
                strings.group_servers,
                vec![
                    server(strings.server, &form.imap_host, &form.imap_port),
                    server(strings.smtp_server, &form.smtp_host, &form.smtp_port),
                    block(self.save_bar(cx)),
                ],
                cx,
            ));

            let remove: Handler = Rc::new(move |_: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    let Some(form) = &mut this.form else { return };
                    if form.confirm_removal {
                        cx.emit(SettingsEvent::RemoveAccount(form.account.id));
                        this.form = None;
                    } else {
                        form.confirm_removal = true;
                    }
                    cx.notify();
                })
            });
            let remove_label = if form.confirm_removal {
                strings.remove_account_confirm
            } else {
                strings.remove_account
            };
            groups.push(group(
                strings.group_danger,
                vec![block(div().flex().child(Button::new(remove_label, remove)))],
                cx,
            ));
        }
        groups.extend(self.client_id_group(cx));
        groups
    }

    pub(super) fn writing(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let strings = t();
        let seconds = Preferences::get(cx).undo_seconds;
        let delays = [0u8, 5, 10, 20, 30]
            .map(|delay| {
                let pick: Handler = Rc::new(move |window: &mut Window, cx: &mut App| {
                    Preferences::change(cx, |s| s.undo_seconds = delay);
                    window.refresh();
                });
                (format!("{delay}s").into(), seconds == delay, pick)
            })
            .into();
        let mut groups = vec![group(
            strings.group_sending,
            vec![row(
                strings.undo_send,
                strings.undo_send_hint,
                choice("undo", delays, cx),
                cx,
            )],
            cx,
        )];
        if let Some(form) = &self.form {
            let (border, hover) = {
                let theme = cx.global::<Theme>();
                (theme.border, theme.hover)
            };
            groups.push(group(
                strings.signature,
                vec![
                    block(self.picker(cx)),
                    block(
                        div()
                            .h(px(140.))
                            .p_2()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(border)
                            .bg(hover)
                            .child(form.signature.clone()),
                    ),
                    block(self.save_bar(cx)),
                ],
                cx,
            ));
        }
        groups
    }
}
