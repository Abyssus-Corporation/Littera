use gpui::{App, Div, div, prelude::*, px};

use crate::ui::{components::panel::panel, theme::Theme};

/// The floating box holding menu items. Blocks clicks from reaching what is behind it.
pub fn menu_surface(cx: &App) -> Div {
    panel(cx)
        .rounded(px(14.))
        .p(px(6.))
        .gap_0p5()
        .shadow_lg()
        .occlude()
}

pub fn menu_separator(cx: &App) -> Div {
    div().h(px(1.)).mx_2().my_1().bg(cx.global::<Theme>().border)
}
