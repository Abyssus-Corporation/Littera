use gpui::{App, RenderOnce, Window, div, prelude::*, px, svg};

use crate::ui::{handler::Handler, icons::Icon, theme::Theme};

/// Small square button showing a single icon, muted until hovered.
#[derive(IntoElement)]
pub struct IconButton {
    icon: Icon,
    on_click: Option<Handler>,
    active: bool,
}

impl IconButton {
    pub fn new(icon: Icon) -> Self {
        Self {
            icon,
            on_click: None,
            active: false,
        }
    }

    /// Draws the icon in the accent colour, for a setting that is on.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(mut self, handler: Handler) -> Self {
        self.on_click = Some(handler);
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (muted, hover, selection, foreground) = (
            theme.muted_foreground,
            theme.hover,
            theme.selection,
            theme.foreground,
        );
        let resting = if self.active { theme.accent } else { muted };
        let group = self.icon.name();

        div()
            .id(group)
            .group(group)
            .flex()
            .items_center()
            .justify_center()
            .size(px(28.))
            .flex_none()
            .rounded_md()
            .cursor_pointer()
            .hover(move |button| button.bg(hover))
            .active(move |button| button.bg(selection))
            .when_some(self.on_click, |button, handler| {
                button.on_click(move |_, window, cx| handler(window, cx))
            })
            .child(
                svg()
                    .path(self.icon.asset_path())
                    .size(px(16.))
                    .text_color(resting)
                    .group_hover(group, move |icon| icon.text_color(foreground)),
            )
    }
}
