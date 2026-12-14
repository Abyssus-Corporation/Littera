use gpui::{App, IntoElement, div, prelude::*, px};

use crate::ui::{components::icon_button::IconButton, handler::Handler, icons::Icon, theme::Theme};

/// What the reader needs to offer zoom and the expanded mode.
pub struct ViewControls {
    /// 1.0 is 100%.
    pub zoom: f32,
    pub expanded: bool,
    pub on_zoom_in: Handler,
    pub on_zoom_out: Handler,
    pub on_zoom_reset: Handler,
    pub on_toggle_expanded: Handler,
}

/// What can be done with the open message.
pub struct MessageActions {
    pub starred: bool,
    pub on_archive: Handler,
    pub on_trash: Handler,
    pub on_star: Handler,
    pub on_reply: Handler,
    pub on_reply_all: Handler,
    pub on_forward: Handler,
    pub on_more: Handler,
}

/// Floating zoom control: out, current level (click to reset), in.
pub fn zoom_pill(controls: &ViewControls, cx: &App) -> impl IntoElement {
    let theme = cx.global::<Theme>();
    let (hover, muted) = (theme.hover, theme.muted_foreground);
    let reset = controls.on_zoom_reset.clone();

    div()
        .absolute()
        .right(px(16.))
        .bottom(px(14.))
        .flex()
        .items_center()
        .gap_0p5()
        .p(px(3.))
        .rounded_full()
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .shadow_md()
        .occlude()
        .child(IconButton::new(Icon::Minus).on_click(controls.on_zoom_out.clone()))
        .child(
            div()
                .id("zoom-reset")
                .on_click(move |_, window, cx| reset(window, cx))
                .w(px(44.))
                .flex()
                .justify_center()
                .py(px(4.))
                .rounded_md()
                .cursor_pointer()
                .hover(move |level| level.bg(hover))
                .text_size(px(12.))
                .text_color(muted)
                .child(format!("{:.0}%", controls.zoom * 100.0)),
        )
        .child(IconButton::new(Icon::Plus).on_click(controls.on_zoom_in.clone()))
}
