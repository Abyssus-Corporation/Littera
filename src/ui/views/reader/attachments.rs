//! The files of the open message.

use gpui::{App, RenderOnce, Window, div, prelude::*, px, svg};

use super::AttachmentHandler;
use crate::{
    mail::models::Attachment,
    ui::{format, icons::Icon, theme::Theme},
};

#[derive(IntoElement)]
pub struct Attachments {
    files: Vec<Attachment>,
    on_open: AttachmentHandler,
}

impl Attachments {
    pub fn new(files: Vec<Attachment>, on_open: AttachmentHandler) -> Self {
        Self { files, on_open }
    }
}

impl RenderOnce for Attachments {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (muted, hover, border) = (theme.muted_foreground, theme.hover, theme.border);
        let on_open = self.on_open;
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .gap_2()
            .children(self.files.into_iter().enumerate().map(|(index, file)| {
                let open = on_open.clone();
                div()
                    .id(("file", index))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .hover(move |chip| chip.bg(hover))
                    .child(
                        svg()
                            .path(Icon::Paperclip.asset_path())
                            .size(px(14.))
                            .text_color(muted),
                    )
                    .child(div().text_size(px(12.)).child(file.name))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(muted)
                            .child(format::size(file.size)),
                    )
                    .on_click(move |_, window, cx| open(index, window, cx))
            }))
    }
}
