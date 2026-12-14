//! Writing a message, as a sheet over the window.

use std::{fs, rc::Rc};

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    PathPromptOptions, SharedString, Window, div, prelude::*, px,
};

use crate::{
    compose::{Draft, OutgoingFile, recipients},
    i18n::t,
    mail::models::{Account, Address},
    ui::{
        actions::{COMPOSE_CONTEXT, SendMessage},
        components::{
            button::Button, icon_button::IconButton, menu::menu_surface, text_input::{TextInput, TextInputEvent},
        },
        format,
        handler::Handler,
        icons::Icon,
        theme::Theme,
    },
};

/// Attachments past this size are refused: most servers would too.
const ATTACHMENT_LIMIT: usize = 25 * 1024 * 1024;

pub enum ComposerEvent {
    Send(Draft),
    /// Closed with something written: keep it.
    Save(Draft),
    Discard,
}

pub struct Composer {
    accounts: Vec<Account>,
    contacts: Vec<Address>,
    /// The recipient field last typed in, which the suggestions fill.
    typing: Option<Entity<TextInput>>,
    /// Everything but the text fields, which live in the inputs.
    draft: Draft,
    /// As opened, to tell whether anything was written.
    original: Draft,
    to: Entity<TextInput>,
    cc: Entity<TextInput>,
    bcc: Entity<TextInput>,
    subject: Entity<TextInput>,
    body: Entity<TextInput>,
    show_copies: bool,
    problem: Option<SharedString>,
}

impl EventEmitter<ComposerEvent> for Composer {}

impl Composer {
    pub fn new(
        draft: Draft,
        accounts: Vec<Account>,
        contacts: Vec<Address>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut field = |text: &str, tab: isize| {
            let text = text.to_string();
            cx.new(|cx| {
                let mut input = TextInput::new("", tab, cx);
                input.set_text(text, cx);
                input
            })
        };
        let to = field(&draft.to, 1);
        let cc = field(&draft.cc, 2);
        let bcc = field(&draft.bcc, 3);
        let subject = field(&draft.subject, 4);
        let body = cx.new(|cx| {
            let mut input = TextInput::new(t().message_placeholder, 5, cx).multiline();
            input.set_text(draft.body.clone(), cx);
            input.move_to_start(cx);
            input
        });

        for input in [&to, &cc, &bcc] {
            cx.subscribe(input, |this, input, event, cx| {
                if matches!(event, TextInputEvent::Changed) {
                    this.typing = Some(input);
                    cx.notify();
                }
            })
            .detach();
        }

        // A reply already knows who it is for, so start on the text.
        let first = if draft.to.is_empty() { &to } else { &body };
        let focus = first.read(cx).focus_handle(cx);
        window.focus(&focus, cx);

        Self {
            accounts,
            contacts,
            typing: None,
            show_copies: !draft.cc.is_empty() || !draft.bcc.is_empty(),
            original: draft.clone(),
            draft,
            to,
            cc,
            bcc,
            subject,
            body,
            problem: None,
        }
    }

    pub fn show_problem(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.problem = Some(problem.into());
        cx.notify();
    }

    fn current(&self, cx: &App) -> Draft {
        let read = |input: &Entity<TextInput>| input.read(cx).text().to_string();
        Draft {
            to: read(&self.to),
            cc: read(&self.cc),
            bcc: read(&self.bcc),
            subject: read(&self.subject),
            body: read(&self.body),
            ..self.draft.clone()
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let draft = self.current(cx);
        cx.emit(ComposerEvent::Send(draft));
    }

    /// Closes, keeping the message if anything changed.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        let draft = self.current(cx);
        let changed = draft.to != self.original.to
            || draft.cc != self.original.cc
            || draft.bcc != self.original.bcc
            || draft.subject != self.original.subject
            || draft.body != self.original.body
            || draft.attachments.len() != self.original.attachments.len();
        cx.emit(if changed {
            ComposerEvent::Save(draft)
        } else {
            ComposerEvent::Discard
        });
    }

    fn attach(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let files = cx
                .background_spawn(async move {
                    paths
                        .into_iter()
                        .map(|path| {
                            let name = path
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            fs::read(&path).map(|bytes| OutgoingFile { name, bytes })
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match files {
                    Ok(files) => {
                        let size: usize = this
                            .draft
                            .attachments
                            .iter()
                            .chain(&files)
                            .map(|file| file.bytes.len())
                            .sum();
                        if size > ATTACHMENT_LIMIT {
                            this.problem = Some(t().attachments_too_large.into());
                        } else {
                            this.draft.attachments.extend(files);
                        }
                    }
                    Err(error) => this.problem = Some(error.to_string().into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The next account to send from.
    fn switch_account(&mut self, cx: &mut Context<Self>) {
        let at = self
            .accounts
            .iter()
            .position(|a| a.id == self.draft.account)
            .unwrap_or(0);
        if let Some(next) = self.accounts.get((at + 1) % self.accounts.len().max(1)) {
            self.draft.account = next.id;
            cx.notify();
        }
    }
}

impl Focusable for Composer {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.body.read(cx).focus_handle(cx)
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = t();
        let theme = cx.global::<Theme>();
        let (muted, border, accent, hover) = (
            theme.muted_foreground,
            theme.border,
            theme.accent,
            theme.hover,
        );
        let view = cx.entity();
        let handler = |action: fn(&mut Self, &mut Context<Self>)| -> Handler {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| action(this, cx)))
        };
        let row = |label: &'static str, input: &Entity<TextInput>| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(56.))
                        .flex_none()
                        .text_size(px(12.))
                        .text_color(muted)
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(input.clone()))
        };
        let from = self
            .accounts
            .iter()
            .find(|a| a.id == self.draft.account)
            .map(|a| a.email.clone())
            .unwrap_or_default();

        let files = self.draft.attachments.iter().enumerate().map(|(index, file)| {
            let view = view.clone();
            div()
                .id(("attachment", index))
                .px_2()
                .py_1()
                .rounded_md()
                .bg(hover)
                .text_size(px(11.))
                .cursor_pointer()
                .child(format!(
                    "{} · {}  ✕",
                    file.name,
                    format::size(file.bytes.len())
                ))
                .on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.draft.attachments.remove(index);
                        cx.notify();
                    })
                })
        });

        let suggestions = self.typing.as_ref().map_or_else(Vec::new, |field| {
            recipients::suggest(field.read(cx).text(), &self.contacts)
                .into_iter()
                .map(|contact| {
                    let (field, view) = (field.clone(), view.clone());
                    let email = contact.email.clone();
                    let label = match &contact.name {
                        Some(name) => format!("{name} <{email}>"),
                        None => email.clone(),
                    };
                    div()
                        .id(SharedString::from(email.clone()))
                        .px_2()
                        .py_0p5()
                        .rounded_md()
                        .text_size(px(12.))
                        .cursor_pointer()
                        .hover(move |row| row.bg(hover))
                        .child(label)
                        .on_click(move |_, window, cx| {
                            field.update(cx, |input, cx| {
                                let text = recipients::complete(input.text(), &email);
                                input.set_text(text, cx);
                            });
                            let focus = field.read(cx).focus_handle(cx);
                            window.focus(&focus, cx);
                            view.update(cx, |this, cx| {
                                this.typing = None;
                                cx.notify();
                            });
                        })
                })
                .collect()
        });

        let sheet = menu_surface(cx)
            .key_context(COMPOSE_CONTEXT)
            .on_action(cx.listener(|this, _: &SendMessage, _, cx| this.send(cx)))
            .w(px(640.))
            .max_w_full()
            .h(px(560.))
            .max_h_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(strings.new_message),
                    )
                    .child(IconButton::new(Icon::X).on_click(handler(Self::close))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .id("compose-from")
                            .flex()
                            .gap_2()
                            .text_size(px(12.))
                            .cursor_pointer()
                            .child(div().w(px(56.)).text_color(muted).child(strings.from))
                            .child(from)
                            .on_click({
                                let view = view.clone();
                                move |_, _, cx| {
                                    view.update(cx, |this, cx| this.switch_account(cx))
                                }
                            }),
                    )
                    .when(!self.show_copies, |line| {
                        let view = view.clone();
                        line.child(
                            div()
                                .id("show-copies")
                                .text_size(px(12.))
                                .text_color(muted)
                                .cursor_pointer()
                                .child("Cc / Bcc")
                                .on_click(move |_, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.show_copies = true;
                                        cx.notify();
                                    })
                                }),
                        )
                    }),
            )
            .child(row(strings.to, &self.to))
            .when(self.show_copies, |sheet| {
                sheet
                    .child(row("Cc", &self.cc))
                    .child(row("Bcc", &self.bcc))
            })
            .children(
                (!suggestions.is_empty())
                    .then(|| div().flex().flex_col().pl(px(64.)).children(suggestions)),
            )
            .child(row(strings.subject, &self.subject))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .pt_2()
                    .border_t_1()
                    .border_color(border)
                    .child(self.body.clone()),
            )
            .child(div().flex().flex_wrap().gap_1().children(files))
            .children(
                self.problem
                    .clone()
                    .map(|problem| div().text_size(px(12.)).text_color(accent).child(problem)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(IconButton::new(Icon::Paperclip).on_click(handler(Self::attach)))
                            .child(IconButton::new(Icon::Trash).on_click(handler(|_, cx| {
                                cx.emit(ComposerEvent::Discard)
                            }))),
                    )
                    .child(Button::new(strings.send, handler(Self::send)).primary()),
            );

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            // Clicks must not reach the mail underneath.
            .child(div().absolute().size_full().occlude())
            .child(sheet.occlude())
    }
}
