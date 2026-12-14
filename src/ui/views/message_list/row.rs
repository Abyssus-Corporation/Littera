use std::sync::Arc;

use gpui::{App, FontWeight, MouseButton, RenderOnce, Window, div, prelude::*, px, svg};

use super::{MenuHandler, SelectHandler};

use crate::{
    i18n::t,
    mail::models::Message,
    ui::{
        components::avatar::Avatar,
        format,
        icons::Icon,
        theme::{ROW_RADIUS, Theme},
    },
};

/// One message in the list: avatar, sender, time, subject and preview.
#[derive(IntoElement)]
pub struct MessageRow {
    message: Arc<Message>,
    selected: bool,
    on_select: SelectHandler,
    on_menu: MenuHandler,
}

impl MessageRow {
    pub fn new(
        message: Arc<Message>,
        selected: bool,
        on_select: SelectHandler,
        on_menu: MenuHandler,
    ) -> Self {
        Self {
            message,
            selected,
            on_select,
            on_menu,
        }
    }
}

impl RenderOnce for MessageRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (hover, selection, muted, accent) = (
            theme.hover,
            theme.selection,
            theme.muted_foreground,
            theme.accent,
        );
        let on_select = self.on_select;
        let on_menu = self.on_menu;
        let message = self.message;
        let (id, unread, flagged) = (message.id, message.unread, message.flagged);
        let sender_name = message.sender_name.clone();
        let subject = if message.subject.is_empty() {
            t().no_subject.to_string()
        } else {
            message.subject.clone()
        };
        let preview = message.preview.clone();
        let received = format::received(message.received);
        let selected = self.selected;

        div()
            .id((
                "message-row",
                (u64::from(id.account) << 32 | u64::from(id.uid)) ^ (u64::from(id.folder) << 16),
            ))
            .on_click(move |event, window, cx| on_select(id, event.modifiers(), window, cx))
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                on_menu(id, event.position, window, cx)
            })
            .flex()
            .gap(px(10.))
            .px(px(10.))
            .py(px(10.))
            .rounded(px(ROW_RADIUS))
            .cursor_pointer()
            .when(selected, |row| row.bg(selection))
            .when(!selected, |row| row.hover(move |row| row.bg(hover)))
            // Unread marker column keeps avatars aligned whether or not a dot shows.
            .child(
                div()
                    .flex_none()
                    .w(px(8.))
                    // Centred on the avatar.
                    .pt(px(14.))
                    .when(unread, |col| {
                        col.child(div().size(px(8.)).rounded_full().bg(accent))
                    }),
            )
            .child(Avatar::new(sender_name.clone()).size(36.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            // Two 18pt lines (sender, subject) match the avatar height.
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(if unread {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .child(sender_name),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .flex_none()
                                    .children(flagged.then(|| {
                                        svg()
                                            .path(Icon::Star.asset_path())
                                            .size(px(11.))
                                            .text_color(accent)
                                    }))
                                    .text_size(px(11.))
                                    .text_color(muted)
                                    .child(received),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .child(subject),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .text_color(muted)
                            .child(preview),
                    ),
            )
    }
}
