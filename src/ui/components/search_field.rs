use gpui::{App, RenderOnce, SharedString, Window, div, prelude::*, px, svg};

use crate::ui::{icons::Icon, theme::Theme};

/// Search box look. Visual only for now: no text input behind it yet.
#[derive(IntoElement)]
pub struct SearchField {
    placeholder: SharedString,
}

impl SearchField {
    pub fn new(placeholder: impl Into<SharedString>) -> Self {
        Self {
            placeholder: placeholder.into(),
        }
    }
}

impl RenderOnce for SearchField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let muted = theme.muted_foreground;

        div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(30.))
            .px(px(10.))
            .rounded_full()
            .bg(theme.hover)
            .text_size(px(13.))
            .line_height(px(18.))
            .text_color(muted)
            .child(
                svg()
                    .path(Icon::Search.asset_path())
                    .size(px(14.))
                    .flex_none()
                    .text_color(muted),
            )
            .child(self.placeholder)
    }
}
