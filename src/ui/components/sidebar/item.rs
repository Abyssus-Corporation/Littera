use gpui::{App, FontWeight, RenderOnce, SharedString, Window, div, prelude::*, px, svg};

use crate::ui::{
    handler::Handler,
    icons::Icon,
    theme::{ROW_RADIUS, Theme},
};

/// A single row in the sidebar: icon, label and optional trailing count.
#[derive(IntoElement)]
pub struct SidebarItem {
    icon: Icon,
    label: SharedString,
    count: Option<u32>,
    active: bool,
    id: Option<SharedString>,
    on_click: Option<Handler>,
}

impl SidebarItem {
    pub fn new(icon: Icon, label: impl Into<SharedString>) -> Self {
        Self {
            icon,
            label: label.into(),
            count: None,
            active: false,
            id: None,
            on_click: None,
        }
    }

    pub fn on_click(mut self, handler: Handler) -> Self {
        self.on_click = Some(handler);
        self
    }

    /// Needed when two rows can share a label.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl RenderOnce for SidebarItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (hover, selection, muted, accent, foreground) = (
            theme.hover,
            theme.selection,
            theme.muted_foreground,
            theme.accent,
            theme.foreground,
        );
        let active = self.active;

        div()
            // An id gives the row hover state; without it GPUI does not repaint on enter/leave.
            .id(self.id.unwrap_or_else(|| self.label.clone()))
            .when_some(self.on_click, |row, on_click| {
                row.on_click(move |_, window, cx| on_click(window, cx))
            })
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(30.))
            .px(px(10.))
            .rounded(px(ROW_RADIUS))
            .text_size(px(13.))
            .line_height(px(18.))
            .cursor_pointer()
            .text_color(foreground)
            .when(active, |row| {
                row.bg(selection).font_weight(FontWeight::MEDIUM)
            })
            .when(!active, |row| {
                row.hover(move |row| row.bg(hover))
                    .active(move |row| row.bg(selection))
            })
            .child(
                // Fixed-width icon column keeps labels aligned across rows.
                div().flex().justify_center().w(px(18.)).flex_none().child(
                    svg()
                        .path(self.icon.asset_path())
                        .size(px(16.))
                        .text_color(accent),
                ),
            )
            .child(div().flex_1().child(self.label))
            .children(self.count.map(|n| {
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active { foreground } else { muted })
                    .child(n.to_string())
            }))
    }
}
