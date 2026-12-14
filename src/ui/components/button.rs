use gpui::{App, FontWeight, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::ui::{
    handler::Handler,
    theme::{ROW_RADIUS, Theme},
};

/// Text button: `primary` is filled with the accent, otherwise it is quiet.
#[derive(IntoElement)]
pub struct Button {
    id: Option<SharedString>,
    label: SharedString,
    primary: bool,
    on_click: Handler,
}

impl Button {
    /// Needed when two buttons on screen share a label.
    pub fn id(mut self, id: &'static str) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn new(label: impl Into<SharedString>, on_click: Handler) -> Self {
        Self {
            id: None,
            label: label.into(),
            primary: false,
            on_click,
        }
    }

    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (accent, surface, muted, hover, selection) = (
            theme.accent,
            theme.surface,
            theme.muted_foreground,
            theme.hover,
            theme.selection,
        );
        let (on_click, primary) = (self.on_click, self.primary);

        div()
            .id(self.id.unwrap_or_else(|| self.label.clone()))
            .on_click(move |_, window, cx| on_click(window, cx))
            .flex()
            .items_center()
            .justify_center()
            .h(px(32.))
            .px(px(12.))
            .rounded(px(ROW_RADIUS))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .when(primary, |button| {
                button
                    .bg(accent)
                    .text_color(surface)
                    .hover(|button| button.opacity(0.9))
                    .active(|button| button.opacity(0.8))
            })
            .when(!primary, |button| {
                button
                    .text_color(muted)
                    .hover(move |button| button.bg(hover))
                    .active(move |button| button.bg(selection))
            })
            .child(self.label)
    }
}
