mod html_body;
mod html_cache;
mod toolbar;

use gpui::{App, FontWeight, ParentElement, RenderOnce, Window, div, prelude::*, px};

use crate::{
    mail::models::Message,
    ui::{
        components::avatar::Avatar,
        handler::Handler,
        theme::{CONTENT_EDGE, Theme},
    },
};
pub use html_cache::{HtmlCache, HtmlImage, HtmlView};
use html_body::HtmlBody;
use toolbar::ReaderToolbar;

/// Right column: actions toolbar and the open message (or an empty state).
#[derive(IntoElement)]
pub struct Reader {
    message: Option<Message>,
    width: f32,
    html: HtmlView,
    on_close: Handler,
}

impl Reader {
    /// `width` is fixed so the content does not reflow while the column animates open.
    pub fn new(message: Option<Message>, width: f32, on_close: Handler) -> Self {
        Self {
            message,
            width,
            html: HtmlView::Absent,
            on_close,
        }
    }

    /// State of the HTML body; without one the plain text is shown.
    pub fn html(mut self, html: HtmlView) -> Self {
        self.html = html;
        self
    }

    /// Width available to the body inside a reader of `width`.
    pub fn body_width(width: f32) -> f32 {
        // Left padding, right padding and the left hairline.
        width - 24.0 - CONTENT_EDGE - 1.0
    }
}

impl RenderOnce for Reader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (muted, border) = (theme.muted_foreground, theme.border);

        let content = match self.message {
            Some(message) => div()
                .id("reader-body")
                .flex()
                .flex_col()
                .flex_1()
                .gap_5()
                .pl(px(24.))
                .pr(px(CONTENT_EDGE))
                .pt_2()
                .pb_8()
                .overflow_y_scroll()
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(message.subject.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .pb_5()
                        .border_b_1()
                        .border_color(border)
                        .child(Avatar::new(message.sender_name.clone()).size(36.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .line_height(px(18.))
                                .child(
                                    // Time shares the name's line so both sit on one axis.
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .child(
                                            div()
                                                .truncate()
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .child(message.sender_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .flex_none()
                                                .text_size(px(12.))
                                                .text_color(muted)
                                                .child(message.received.clone()),
                                        ),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(muted)
                                        .child(format!("{} · to me", message.sender_email)),
                                ),
                        ),
                )
                .child(match self.html {
                    HtmlView::Ready(html) => HtmlBody::new(html).into_any_element(),
                    HtmlView::Loading => div()
                        .text_size(px(13.))
                        .text_color(muted)
                        .child("Loading…")
                        .into_any_element(),
                    HtmlView::Absent => div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .text_size(px(14.))
                        .line_height(px(22.))
                        .children(message.body.split("\n\n").map(|p| div().child(p.to_string())))
                        .into_any_element(),
                })
                .into_any_element(),
            None => div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .text_size(px(13.))
                .text_color(muted)
                .child("No message selected")
                .into_any_element(),
        };

        // A hairline, not a gap: the reader shares the list's surface.
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .h_full()
            .border_l_1()
            .border_color(border)
            .child(ReaderToolbar::new(self.on_close))
            .child(content)
    }
}
