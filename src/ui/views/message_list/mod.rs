mod row;

use std::rc::Rc;

use gpui::{App, Window, FontWeight, ParentElement, RenderOnce, div, prelude::*, px};

use crate::{
    mail::models::Message,
    ui::{
        components::{
            icon_button::IconButton, panel_header::PanelHeader,
            search_field::SearchField,
        },
        handler::Handler,
        icons::Icon,
        theme::Theme,
    },
};
use row::MessageRow;

/// Called with the id of the message the user clicked.
pub type SelectHandler = Rc<dyn Fn(u32, &mut Window, &mut App)>;

/// Middle column: mailbox title, search and the list of messages.
#[derive(IntoElement)]
pub struct MessageList {
    title: &'static str,
    messages: Vec<Message>,
    selected: Option<u32>,
    on_select: SelectHandler,
    /// Set when the sidebar is closed: shows a toggle and (on macOS) clears the traffic lights.
    on_show_sidebar: Option<Handler>,
}

impl MessageList {
    pub const MIN_WIDTH: f32 = 340.0;
    /// Room for the macOS traffic lights when nothing to their left hosts them.
    const TRAFFIC_LIGHTS_INSET: f32 = 72.0;

    pub fn new(
        title: &'static str,
        messages: Vec<Message>,
        selected: Option<u32>,
        on_select: SelectHandler,
    ) -> Self {
        Self {
            title,
            messages,
            selected,
            on_select,
            on_show_sidebar: None,
        }
    }

    pub fn on_show_sidebar(mut self, handler: Handler) -> Self {
        self.on_show_sidebar = Some(handler);
        self
    }
}

impl RenderOnce for MessageList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.global::<Theme>().muted_foreground;
        let unread = self.messages.iter().filter(|m| m.unread).count();

        let rows = self.messages.into_iter().map(|message| {
            let selected = self.selected == Some(message.id);
            MessageRow::new(message, selected, self.on_select.clone())
        });
        let inset = if self.on_show_sidebar.is_some() && cfg!(target_os = "macos") {
            Self::TRAFFIC_LIGHTS_INSET
        } else {
            0.0
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(Self::MIN_WIDTH))
            .h_full()
            .child(
                PanelHeader::new()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pl(px(inset))
                            .children(
                                self.on_show_sidebar
                                    .map(|show| IconButton::new(Icon::PanelLeft).on_click(show)),
                            )
                            .child(div().flex().flex_col()
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .line_height(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .line_height(px(14.))
                                    .text_color(muted)
                                    .child(format!("{unread} unread")),
                            )),
                    )
                    .child(IconButton::new(Icon::SquarePen)),
            )
            .child(div().px_2().pb_2().child(SearchField::new("Search")))
            .child(
                div()
                    .id("message-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap_0p5()
                    .px_2()
                    .pb_2()
                    .overflow_y_scroll()
                    .children(rows),
            )
    }
}
