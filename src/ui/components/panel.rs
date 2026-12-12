use gpui::{App, Div, div, prelude::*, px};

use crate::ui::theme::{PANEL_RADIUS, Theme};

/// A raised, rounded surface floating over the window canvas. Style it further as a normal `Div`.
pub fn panel(cx: &App) -> Div {
    let theme = cx.global::<Theme>();

    div()
        .flex()
        .flex_col()
        .rounded(px(PANEL_RADIUS))
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .text_color(theme.foreground)
        .shadow_md()
        .overflow_hidden()
}
