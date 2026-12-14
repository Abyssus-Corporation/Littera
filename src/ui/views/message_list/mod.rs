//! Middle column: mailbox title, search, filters and the list of messages.

mod filter;
mod row;

use std::{collections::HashSet, rc::Rc, sync::Arc};

use gpui::{
    App, Entity, FontWeight, Modifiers, ParentElement, Pixels, Point, RenderOnce, Window, div,
    prelude::*, px,
};

use crate::{
    i18n::t,
    mail::models::{Message, MessageId},
    ui::{
        components::{
            button::Button, icon_button::IconButton, panel_header::PanelHeader,
            text_input::TextInput,
        },
        handler::Handler,
        icons::Icon,
        theme::Theme,
    },
};
use filter::FilterBar;
pub use filter::{Filter, FilterHandler};
use row::MessageRow;

/// Called with the message the user clicked and the keys held.
pub type SelectHandler = Rc<dyn Fn(MessageId, Modifiers, &mut Window, &mut App)>;

/// Called to open the context menu of a message at a point.
pub type MenuHandler = Rc<dyn Fn(MessageId, Point<Pixels>, &mut Window, &mut App)>;

/// What can be done with the checked messages.
pub struct BulkActions {
    pub count: usize,
    pub on_archive: Handler,
    pub on_trash: Handler,
    pub on_read: Handler,
    pub on_unread: Handler,
    pub on_star: Handler,
    pub on_clear: Handler,
}

/// Everything the list needs from the window.
pub struct ListProps {
    pub title: String,
    pub messages: Vec<Arc<Message>>,
    pub selected: Option<MessageId>,
    pub checked: HashSet<MessageId>,
    /// Replaces the unread count while syncing or after a failure.
    pub notice: Option<&'static str>,
    pub search: Entity<TextInput>,
    pub filter: Filter,
    pub on_filter: FilterHandler,
    pub on_select: SelectHandler,
    pub on_menu: MenuHandler,
    pub on_refresh: Handler,
    /// Present when something listed is unread.
    pub on_read_all: Option<Handler>,
    pub on_compose: Handler,
    pub bulk: Option<BulkActions>,
    /// Fetching more from the server: further back, or matching the search.
    pub more: Option<(&'static str, Handler)>,
    /// Set when the sidebar is closed: shows a toggle and (on macOS) clears the
    /// traffic lights.
    pub on_show_sidebar: Option<Handler>,
}

#[derive(IntoElement)]
pub struct MessageList {
    props: ListProps,
}

impl MessageList {
    pub const MIN_WIDTH: f32 = 340.0;
    /// Room for the macOS traffic lights when nothing to their left hosts them.
    const TRAFFIC_LIGHTS_INSET: f32 = 72.0;

    pub fn new(props: ListProps) -> Self {
        Self { props }
    }
}

fn bulk_bar(bulk: BulkActions) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .px_3()
        .pb_2()
        .text_size(px(12.))
        .child((t().selected_count)(bulk.count))
        .child(
            div()
                .flex()
                .child(IconButton::new(Icon::Archive).on_click(bulk.on_archive))
                .child(IconButton::new(Icon::Trash).on_click(bulk.on_trash))
                .child(IconButton::new(Icon::MailOpen).on_click(bulk.on_read))
                .child(IconButton::new(Icon::Mail).on_click(bulk.on_unread))
                .child(IconButton::new(Icon::Star).on_click(bulk.on_star))
                .child(IconButton::new(Icon::X).on_click(bulk.on_clear)),
        )
}

impl RenderOnce for MessageList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = self.props;
        let muted = cx.global::<Theme>().muted_foreground;
        let unread = props.messages.iter().filter(|m| m.unread).count();

        let empty = (props.messages.is_empty() && props.notice.is_none()).then(|| {
            div()
                .pt(px(40.))
                .flex()
                .justify_center()
                .text_size(px(13.))
                .text_color(muted)
                .child(t().empty_inbox)
        });
        let subtitle = props
            .notice
            .map_or_else(|| (t().unread_count)(unread), str::to_string);
        let rows = props.messages.into_iter().map(|message| {
            let selected =
                props.selected == Some(message.id) || props.checked.contains(&message.id);
            MessageRow::new(
                message,
                selected,
                props.on_select.clone(),
                props.on_menu.clone(),
            )
        });
        let inset = if props.on_show_sidebar.is_some() && cfg!(target_os = "macos") {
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
                                props
                                    .on_show_sidebar
                                    .map(|show| IconButton::new(Icon::PanelLeft).on_click(show)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .line_height(px(18.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(props.title),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .line_height(px(14.))
                                            .text_color(muted)
                                            .truncate()
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .gap_1()
                            .children(
                                props
                                    .on_read_all
                                    .map(|read| IconButton::new(Icon::CheckCheck).on_click(read)),
                            )
                            .child(IconButton::new(Icon::RefreshCw).on_click(props.on_refresh))
                            .child(IconButton::new(Icon::SquarePen).on_click(props.on_compose)),
                    ),
            )
            .child(div().px_2().pb_2().child(props.search))
            .child(FilterBar::new(props.filter, props.on_filter))
            .children(props.bulk.map(bulk_bar))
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
                    .children(rows)
                    .children(empty)
                    .children(props.more.map(|(label, handler)| {
                        div()
                            .flex_none()
                            .py_2()
                            .flex()
                            .justify_center()
                            .child(Button::new(label, handler))
                    })),
            )
    }
}
