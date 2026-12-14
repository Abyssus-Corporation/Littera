//! What is happening to the message just sent, at the bottom of the window.

use gpui::{App, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::ui::{components::button::Button, handler::Handler, theme::Theme};

#[derive(IntoElement)]
pub struct OutboxToast {
    text: SharedString,
    action: Option<(&'static str, Handler)>,
}

impl OutboxToast {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            action: None,
        }
    }

    pub fn action(mut self, label: &'static str, handler: Handler) -> Self {
        self.action = Some((label, handler));
        self
    }
}

impl RenderOnce for OutboxToast {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (surface, border) = (theme.surface, theme.border);
        div()
            .absolute()
            .bottom(px(20.))
            .left_0()
            .w_full()
            .flex()
            .justify_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .max_w(px(520.))
                    .px_4()
                    .py_2()
                    .rounded_lg()
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .shadow_lg()
                    .text_size(px(12.))
                    .child(self.text)
                    .children(
                        self.action
                            .map(|(label, handler)| Button::new(label, handler)),
                    )
                    .occlude(),
            )
    }
}
