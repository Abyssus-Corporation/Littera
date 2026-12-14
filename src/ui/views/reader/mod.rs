mod attachments;
mod controls;
mod html_body;
mod html_cache;
mod toolbar;

use std::sync::Arc;

use gpui::{App, FontWeight, ParentElement, RenderOnce, Window, div, prelude::*, px};

use crate::{
    i18n::t,
    mail::models::Message,
    ui::{
        components::{avatar::Avatar, button::Button, linked_text::LinkedText},
        format,
        handler::Handler,
        theme::{CONTENT_EDGE, Theme},
    },
};
use attachments::Attachments;
use controls::zoom_pill;
pub use controls::{MessageActions, ViewControls};
use html_body::HtmlBody;
pub use html_body::PointerHandler;
pub use html_cache::{HtmlCache, HtmlImage, HtmlView};
use toolbar::ReaderToolbar;

/// Called with the position of the attachment the user clicked.
pub type AttachmentHandler = std::rc::Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Right column: actions toolbar and the open message (or an empty state).
#[derive(IntoElement)]
pub struct Reader {
    message: Option<Arc<Message>>,
    width: f32,
    html: HtmlView,
    on_close: Handler,
    controls: ViewControls,
    actions: MessageActions,
    on_pointer: PointerHandler,
    hovered_link: Option<String>,
    on_show_sidebar: Option<Handler>,
    /// Present while remote images are blocked.
    on_load_images: Option<Handler>,
    on_attachment: Option<AttachmentHandler>,
}

impl Reader {
    /// `width` is fixed so the content does not reflow while the column animates open.
    pub fn new(
        message: Option<Arc<Message>>,
        width: f32,
        on_close: Handler,
        controls: ViewControls,
        actions: MessageActions,
        on_pointer: PointerHandler,
    ) -> Self {
        Self {
            message,
            width,
            html: HtmlView::Absent,
            on_close,
            controls,
            actions,
            on_pointer,
            hovered_link: None,
            on_show_sidebar: None,
            on_load_images: None,
            on_attachment: None,
        }
    }

    /// State of the HTML body; without one the plain text is shown.
    pub fn html(mut self, html: HtmlView) -> Self {
        self.html = html;
        self
    }

    /// Shown at the bottom so a link can be checked before clicking it.
    pub fn hovered_link(mut self, link: Option<String>) -> Self {
        self.hovered_link = link;
        self
    }

    pub fn on_show_sidebar(mut self, handler: Option<Handler>) -> Self {
        self.on_show_sidebar = handler;
        self
    }

    pub fn on_load_images(mut self, handler: Option<Handler>) -> Self {
        self.on_load_images = handler;
        self
    }

    pub fn on_attachment(mut self, handler: AttachmentHandler) -> Self {
        self.on_attachment = Some(handler);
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
        let zoom = self.controls.zoom;
        let pill = self
            .message
            .is_some()
            .then(|| zoom_pill(&self.controls, cx));
        let theme = cx.global::<Theme>();
        let (muted, border, surface) = (theme.muted_foreground, theme.border, theme.surface);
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
                        .child(if message.subject.is_empty() {
                            t().no_subject.to_string()
                        } else {
                            message.subject.clone()
                        }),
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
                                                .child(format::received(message.received)),
                                        ),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(muted)
                                        .child((t().sent_to_me)(&message.sender_email)),
                                ),
                        ),
                )
                .children(
                    self.on_attachment
                        .filter(|_| !message.attachments.is_empty())
                        .map(|open| Attachments::new(message.attachments.clone(), open)),
                )
                .children(self.on_load_images.map(|load| {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(muted)
                                .child(t().images_blocked),
                        )
                        .child(Button::new(t().load_images, load))
                }))
                .child(match self.html {
                    HtmlView::Ready(html) => HtmlBody::new(
                        html,
                        Self::body_width(self.width),
                        self.on_pointer.clone(),
                        self.hovered_link.is_some(),
                    )
                    .into_any_element(),
                    HtmlView::Loading => div()
                        .text_size(px(13.))
                        .text_color(muted)
                        .child(t().loading)
                        .into_any_element(),
                    HtmlView::Absent => div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .text_size(px(14. * zoom))
                        .line_height(px(22. * zoom))
                        .children(message.body.split("\n\n").enumerate().map(
                            |(index, paragraph)| {
                                div().child(LinkedText::new(("paragraph", index), paragraph))
                            },
                        ))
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
                .child(t().no_message_selected)
                .into_any_element(),
        };

        // A hairline, not a gap: the reader shares the list's surface.
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .h_full()
            .relative()
            .when(!self.controls.expanded, |reader| {
                reader.border_l_1().border_color(border)
            })
            .child(
                ReaderToolbar::new(
                    self.on_close,
                    self.controls.expanded,
                    self.controls.on_toggle_expanded.clone(),
                    self.actions,
                )
                .on_show_sidebar(self.on_show_sidebar),
            )
            .child(content)
            .children(pill)
            .children(self.hovered_link.map(|link| {
                div()
                    .absolute()
                    .left(px(16.))
                    .bottom(px(16.))
                    .max_w(px(self.width - 190.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded_md()
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .text_size(px(11.))
                    .text_color(muted)
                    .truncate()
                    .child(link)
            }))
    }
}
