use gpui::{App, ParentElement, RenderOnce, Window, div, prelude::*, px};

use crate::ui::{
    components::{icon_button::IconButton, panel_header::PanelHeader},
    handler::Handler,
    icons::Icon,
};

/// Message actions: organize on the left, respond on the right.
#[derive(IntoElement)]
pub struct ReaderToolbar {
    on_close: Handler,
    expanded: bool,
    on_toggle_expanded: Handler,
    /// Set when this toolbar is at the window's left edge and the sidebar is closed.
    on_show_sidebar: Option<Handler>,
}

impl ReaderToolbar {
    /// Room for the macOS traffic lights.
    const TRAFFIC_LIGHTS_INSET: f32 = 72.0;

    pub fn new(on_close: Handler, expanded: bool, on_toggle_expanded: Handler) -> Self {
        Self {
            on_close,
            expanded,
            on_toggle_expanded,
            on_show_sidebar: None,
        }
    }

    pub fn on_show_sidebar(mut self, handler: Option<Handler>) -> Self {
        self.on_show_sidebar = handler;
        self
    }
}

impl RenderOnce for ReaderToolbar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let inset = if self.on_show_sidebar.is_some() && cfg!(target_os = "macos") {
            Self::TRAFFIC_LIGHTS_INSET
        } else {
            0.0
        };
        let expand_icon = if self.expanded {
            Icon::Minimize2
        } else {
            Icon::Maximize2
        };

        PanelHeader::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .pl(px(inset))
                    .children(
                        self.on_show_sidebar
                            .map(|show| IconButton::new(Icon::PanelLeft).on_click(show)),
                    )
                    .child(IconButton::new(expand_icon).on_click(self.on_toggle_expanded))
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
