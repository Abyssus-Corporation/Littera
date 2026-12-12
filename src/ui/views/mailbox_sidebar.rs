use gpui::{
    App, FontWeight, ParentElement, RenderOnce, Window, WindowControlArea, div, prelude::*, px,
    svg,
};

use super::account_switcher::AccountTrigger;
use crate::{
    i18n::t,
    ui::{
        components::{
            icon_button::IconButton,
            sidebar::{Sidebar, SidebarGroup, SidebarItem},
        },
        handler::Handler,
        icons::Icon,
        theme::CONTENT_EDGE,
    },
};

/// The app's sidebar: mailbox navigation built from the generic `Sidebar` component.
#[derive(IntoElement)]
pub struct MailboxSidebar {
    on_toggle: Handler,
    inbox_unread: u32,
    account: AccountTrigger,
}

impl MailboxSidebar {
    pub fn new(on_toggle: Handler, inbox_unread: u32, account: AccountTrigger) -> Self {
        Self {
            on_toggle,
            inbox_unread,
            account,
        }
    }
}

impl RenderOnce for MailboxSidebar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let inbox = SidebarItem::new(Icon::Inbox, t().inbox).active(true);
        let inbox = match self.inbox_unread {
            0 => inbox,
            unread => inbox.count(unread),
        };

        Sidebar::new()
            .header(header(self.on_toggle))
            .child(
                SidebarGroup::new()
                    .child(inbox)
                    .child(SidebarItem::new(Icon::Star, t().starred))
                    .child(SidebarItem::new(Icon::Send, t().sent))
                    .child(SidebarItem::new(Icon::File, t().drafts))
                    .child(SidebarItem::new(Icon::Archive, t().archive))
                    .child(SidebarItem::new(Icon::Trash, t().trash)),
            )
            .footer(self.account)
    }
}

/// Top bar. On macOS the traffic lights sit at the left, so only the toggle is drawn;
/// other platforms show the brand instead (they keep their native titlebar).
fn header(on_toggle: Handler) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(52.))
        .pl(px(CONTENT_EDGE))
        .pr(px(CONTENT_EDGE - 6.))
        .window_control_area(WindowControlArea::Drag)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .when(!cfg!(target_os = "macos"), |brand| {
                    brand
                        .child(svg().path(Icon::Mail.asset_path()).size(px(18.)))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Littera"),
                        )
                }),
        )
        .child(IconButton::new(Icon::PanelLeft).on_click(on_toggle))
}
