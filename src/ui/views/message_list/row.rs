use gpui::{App, FontWeight, RenderOnce, Window, div, prelude::*, px};

use super::SelectHandler;

use crate::{
    mail::models::Message,
    ui::{components::avatar::Avatar, theme::{ROW_RADIUS, Theme}},
};

/// One message in the list: avatar, sender, time, subject and preview.
#[derive(IntoElement)]
pub struct MessageRow {
    message: Message,
    selected: bool,
    on_select: SelectHandler,
}

impl MessageRow {
    pub fn new(message: Message, selected: bool, on_select: SelectHandler) -> Self {
        Self {
            message,
            selected,
            on_select,
        }
    }
}

impl RenderOnce for MessageRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (hover, selection, muted, accent) =
            (theme.hover, theme.selection, theme.muted_foreground, theme.accent);
        let on_select = self.on_select;
        let Message {
            id,
            sender_name,
            subject,
            preview,
            received,
            unread,
            ..
        } = self.message;
        let selected = self.selected;

        div()
            .id(("message-row", id as usize))
            .on_click(move |_, window, cx| on_select(id, window, cx))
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
                                    .flex_none()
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
