use std::rc::Rc;

use gpui::{
    AppContext, Context, Entity, EventEmitter, Focusable, FontWeight, Subscription, Window,
    WindowControlArea, div, prelude::*, px, svg,
};

use super::field::field;
use crate::{
    i18n::t,
    accounts::oauth,
    config::oauth_apps,
    mail::models::{AuthKind, ImapSettings},
    state::{LoginStatus, MailState, NewAccount},
    ui::{
        components::{
            button::Button,
            panel::panel,
            text_input::{TextInput, TextInputEvent},
        },
        format::mail_error,
        handler::Handler,
        icons::Icon,
        theme::Theme,
    },
};

/// The user asked to leave the form without signing in.
pub struct LoginDismissed;

pub struct LoginForm {
    state: Entity<MailState>,
    name: Entity<TextInput>,
    email: Entity<TextInput>,
    password: Entity<TextInput>,
    server: Entity<TextInput>,
    port: Entity<TextInput>,
    /// Input problem found before contacting the server.
    problem: Option<&'static str>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<LoginDismissed> for LoginForm {}

impl LoginForm {
    pub fn new(state: Entity<MailState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let strings = t();
        let mut input = |placeholder: &'static str, tab: isize| {
            cx.new(|cx| TextInput::new(placeholder, tab, cx))
        };
        let name = input(strings.name_placeholder, 1);
        let email = input(strings.email_placeholder, 2);
        let server = input(strings.server_placeholder, 4);
        let port = input("", 5);
        let password = cx.new(|cx| TextInput::new("", 3, cx).masked());
        port.update(cx, |port, cx| {
            port.set_text(ImapSettings::DEFAULT_PORT.to_string(), cx)
        });

        let mut subscriptions = vec![cx.observe(&state, |_, _, cx| cx.notify())];
        for input in [&name, &email, &password, &server, &port] {
            subscriptions.push(cx.subscribe_in(input, window, Self::on_input));
        }

        Self {
            state,
            name,
            email,
            password,
            server,
            port,
            problem: None,
            _subscriptions: subscriptions,
        }
    }

    /// Clears the form and puts the cursor on the email.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.name, &self.email, &self.password, &self.server] {
            input.update(cx, |input, cx| input.set_text("", cx));
        }
        self.port.update(cx, |port, cx| {
            port.set_text(ImapSettings::DEFAULT_PORT.to_string(), cx)
        });
        self.problem = None;
        let email = self.email.read(cx).focus_handle(cx);
        window.focus(&email, cx);
        cx.notify();
    }

    fn on_input(
        &mut self,
        _: &Entity<TextInput>,
        event: &TextInputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextInputEvent::Submit => self.submit(cx),
            TextInputEvent::Changed => {
                self.problem = None;
                cx.notify();
            }
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if *self.state.read(cx).login_status() == LoginStatus::Connecting {
            return;
        }
        let read = |input: &Entity<TextInput>| input.read(cx).text().trim().to_string();
        let (name, email, server, port) = (
            read(&self.name),
            read(&self.email),
            read(&self.server),
            read(&self.port),
        );
        // Not trimmed: spaces can be part of a password.
        let password = self.password.read(cx).text().to_string();

        self.problem = if email.is_empty() || password.is_empty() || server.is_empty() {
            Some(t().missing_fields)
        } else if port.parse::<u16>().map_or(true, |port| port == 0) {
            Some(t().invalid_port)
        } else {
            None
        };
        if self.problem.is_none() {
            let name = if name.is_empty() {
                email.split('@').next().unwrap_or(&email).to_string()
            } else {
                name
            };
            let account = NewAccount {
                name,
                email,
                password,
                auth: AuthKind::Password,
                imap: ImapSettings {
                    host: server,
                    port: port.parse().unwrap_or(ImapSettings::DEFAULT_PORT),
                },
            };
            self.state
                .update(cx, |state, cx| state.sign_in(account, cx));
        }
        cx.notify();
    }

    /// Provider-specific advice for the server typed so far.
    fn hint(&self, cx: &Context<Self>) -> Option<&'static str> {
        match self.server.read(cx).text().trim() {
            "imap.gmail.com" | "imap.mail.me.com" => Some(t().app_password_hint),
            "outlook.office365.com" => Some(t().oauth_hint),
            _ => None,
        }
    }
}

impl Render for LoginForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = t();
        let has_accounts = !self.state.read(cx).accounts().is_empty();
        let status = self.state.read(cx).login_status().clone();
        let connecting = status == LoginStatus::Connecting;
        let error = self.problem.or(match &status {
            LoginStatus::Failed(error) => Some(mail_error(error)),
            _ => None,
        });
        let hint = self.hint(cx);
        let theme = cx.global::<Theme>();
        let (muted, accent, selection) =
            (theme.muted_foreground, theme.accent, theme.selection);

        let view = cx.entity();
        let on_submit: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.submit(cx)))
        };
        let on_cancel: Handler = {
            let state = self.state.clone();
            Rc::new(move |_, cx| state.update(cx, |state, cx| state.cancel_sign_in(cx)))
        };
        let on_back: Handler =
            Rc::new(move |_, cx| view.update(cx, |_, cx| cx.emit(LoginDismissed)));

        let apps = oauth_apps::load();
        let providers = [
            (AuthKind::Google, strings.sign_in_google),
            (AuthKind::Microsoft, strings.sign_in_microsoft),
        ]
        .into_iter()
        .filter(|(kind, _)| !connecting && oauth::configured(*kind, &apps))
        .map(|(kind, label)| {
            let state = self.state.clone();
            Button::new(
                label,
                Rc::new(move |_: &mut Window, cx: &mut gpui::App| {
                    state.update(cx, |state, cx| state.sign_in_with(kind, cx))
                }),
            )
        })
        .collect::<Vec<_>>();

        let card = panel(cx)
            .w(px(380.))
            .p(px(24.))
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .pb(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(48.))
                            .rounded(px(14.))
                            .bg(selection)
                            .child(
                                svg()
                                    .path(Icon::Mail.asset_path())
                                    .size(px(24.))
                                    .text_color(accent),
                            ),
                    )
                    .child(
                        div()
                            .pt(px(6.))
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if has_accounts {
                                strings.add_account
                            } else {
                                strings.welcome_title
                            }),
                    )
                    .child(div().text_size(px(12.)).text_color(muted).child(
                        if has_accounts {
                            strings.add_account_subtitle
                        } else {
                            strings.welcome_subtitle
                        },
                    )),
            )
            .children(providers)
            .child(field(strings.name, &self.name))
            .child(field(strings.email, &self.email))
            .child(field(strings.password, &self.password))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(field(strings.server, &self.server).flex_1().min_w_0())
                    .child(field(strings.port, &self.port).w(px(72.))),
            )
            .children(hint.map(|hint| div().text_size(px(11.)).text_color(muted).child(hint)))
            .children(error.map(|error| div().text_size(px(12.)).text_color(accent).child(error)))
            .child(if connecting {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(4.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(muted)
                            .child(strings.connecting),
                    )
                    .child(Button::new(strings.cancel, on_cancel))
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .pt(px(4.))
                    .child(Button::new(strings.sign_in, on_submit).primary())
                    .when(has_accounts, |actions| {
                        actions.child(Button::new(strings.back, on_back))
                    })
            });

        div()
            .id("login")
            .flex()
            .flex_col()
            .size_full()
            // The window has no title bar: this strip is what drags it.
            .child(div().h(px(40.)).flex_none().window_control_area(WindowControlArea::Drag))
            .child(
                div()
                    .id("login-scroll")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .items_center()
                    .overflow_y_scroll()
                    .child(div().my_auto().pb(px(32.)).child(card)),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::ui::{components::text_input, theme::Theme};

    fn text(input: &Entity<TextInput>, cx: &mut VisualTestContext) -> String {
        input.read_with(cx, |input, _| input.text().to_string())
    }

    /// Draws the real form and drives it from the keyboard. Nothing is submitted with
    /// complete data, so neither the network nor the keychain is touched.
    #[gpui::test]
    fn typing_tabbing_and_validation(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::dark());
            text_input::bind_keys(cx);
        });
        let (form, cx) = cx.add_window_view(|window, cx| {
            let state = cx.new(MailState::new);
            LoginForm::new(state, window, cx)
        });
        form.update_in(cx, |form, window, cx| form.reset(window, cx));
        cx.run_until_parked();
        let (email, password, server) = form.read_with(cx, |form, _| {
            (
                form.email.clone(),
                form.password.clone(),
                form.server.clone(),
            )
        });

        cx.simulate_input("ana@example.test");
        assert_eq!(text(&email, cx), "ana@example.test");
        // The server is only what the user types.
        assert_eq!(text(&server, cx), "");

        cx.simulate_keystrokes("enter");
        let problem = form.read_with(cx, |form, _| form.problem);
        assert_eq!(problem, Some(t().missing_fields));

        cx.simulate_keystrokes("tab");
        cx.simulate_input("sénha longa o bastante para rolar o campo ".repeat(3).as_str());
        cx.simulate_keystrokes("left left backspace shift-left home end");
        assert!(text(&password, cx).starts_with("sénha"));
        assert_eq!(text(&email, cx), "ana@example.test");
    }
}
