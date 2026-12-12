use gpui::{App, ParentElement, RenderOnce, Window, div, prelude::*};

use crate::ui::{
    components::{icon_button::IconButton, panel_header::PanelHeader},
    handler::Handler,
    icons::Icon,
};

/// Message actions: organize on the left, respond on the right.
#[derive(IntoElement)]
pub struct ReaderToolbar {
    on_close: Handler,
}

impl ReaderToolbar {
    pub fn new(on_close: Handler) -> Self {
        Self { on_close }
    }
}

impl RenderOnce for ReaderToolbar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        PanelHeader::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(IconButton::new(Icon::Archive))
                    .child(IconButton::new(Icon::Trash))
                    .child(IconButton::new(Icon::Flag)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(IconButton::new(Icon::Reply))
                    .child(IconButton::new(Icon::ReplyAll))
                    .child(IconButton::new(Icon::Forward))
                    .child(IconButton::new(Icon::Ellipsis))
                    .child(IconButton::new(Icon::X).on_click(self.on_close)),
            )
    }
}
