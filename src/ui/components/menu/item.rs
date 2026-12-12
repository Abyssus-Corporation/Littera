use gpui::{AnyElement, App, RenderOnce, SharedString, Window, div, prelude::*, px, svg};

use crate::ui::{
    handler::Handler,
    icons::Icon,
    theme::{ROW_RADIUS, Theme},
};

/// One menu row: leading element, label with optional detail, and a checkmark when selected.
#[derive(IntoElement)]
pub struct MenuItem {
    id: SharedString,
    leading: AnyElement,
    label: SharedString,
    detail: Option<SharedString>,
    checked: bool,
    on_click: Handler,
}

impl MenuItem {
    pub fn new(
        id: impl Into<SharedString>,
        leading: impl IntoElement,
        label: impl Into<SharedString>,
        on_click: Handler,
    ) -> Self {
        Self {
            id: id.into(),
            leading: leading.into_any_element(),
            label: label.into(),
            detail: None,
            checked: false,
            on_click,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

impl RenderOnce for MenuItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (hover, selection, muted, accent) = (
            theme.hover,
            theme.selection,
            theme.muted_foreground,
            theme.accent,
        );
        let on_click = self.on_click;

        div()
            .id(self.id)
            .on_click(move |_, window, cx| on_click(window, cx))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(ROW_RADIUS))
            .cursor_pointer()
            .hover(move |row| row.bg(hover))
            .active(move |row| row.bg(selection))
            // Fixed column so labels line up under avatars and icons alike.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_center()
                    .w(px(26.))
                    .child(self.leading),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .child(self.label),
                    )
                    .children(self.detail.map(|detail| {
                        div()
                            .truncate()
                            .text_size(px(11.))
                            .line_height(px(15.))
                            .text_color(muted)
                            .child(detail)
                    })),
            )
            .when(self.checked, |row| {
                row.child(
                    svg()
                        .path(Icon::Check.asset_path())
                        .size(px(14.))
                        .flex_none()
                        .text_color(accent),
                )
            })
    }
}
