use gpui::{
    App, FontWeight, ParentElement, RenderOnce, Window, WindowControlArea, div, prelude::*, px, svg,
};

use std::rc::Rc;

use super::account_switcher::AccountTrigger;
use crate::{
    i18n::t,
    mail::models::{Folder, Role},
    state::View,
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

/// Called with the view the user picked.
pub type OpenHandler = Rc<dyn Fn(View, &mut Window, &mut App)>;

/// The app's sidebar: mailbox navigation built from the generic `Sidebar` component.
#[derive(IntoElement)]
pub struct MailboxSidebar {
    on_toggle: Handler,
    on_open: OpenHandler,
    view: View,
    inbox_unread: u32,
    /// Folders without a role, with their account.
    folders: Vec<(u32, Folder)>,
    account: AccountTrigger,
}

impl MailboxSidebar {
    pub fn new(
        on_toggle: Handler,
        on_open: OpenHandler,
        view: View,
        inbox_unread: u32,
        folders: Vec<(u32, Folder)>,
        account: AccountTrigger,
    ) -> Self {
        Self {
            on_toggle,
            on_open,
            view,
            inbox_unread,
            folders,
            account,
        }
    }
}

impl RenderOnce for MailboxSidebar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let item = |icon: Icon, label: &str, target: View| {
            let on_open = self.on_open.clone();
            let active = self.view == target;
            SidebarItem::new(icon, label.to_string())
                .active(active)
                .on_click(Rc::new(move |window, cx| {
                    on_open(target.clone(), window, cx)
                }))
        };
        let strings = t();

        let inbox = item(Icon::Inbox, strings.inbox, View::Role(Role::Inbox));
        let inbox = match self.inbox_unread {
            0 => inbox,
            unread => inbox.count(unread),
        };
        let mailboxes = SidebarGroup::new()
            .child(inbox)
            .child(item(Icon::Star, strings.starred, View::Starred))
            .child(item(Icon::Send, strings.sent, View::Role(Role::Sent)))
            .child(item(Icon::File, strings.drafts, View::Role(Role::Drafts)))
            .child(item(
                Icon::Archive,
                strings.archive,
                View::Role(Role::Archive),
            ))
            .child(item(Icon::Ban, strings.spam, View::Role(Role::Junk)))
            .child(item(Icon::Trash, strings.trash, View::Role(Role::Trash)));

        let folders = (!self.folders.is_empty()).then(|| {
            SidebarGroup::new()
                .label(strings.folders)
                .children(self.folders.iter().map(|(account, folder)| {
                    let view = View::Custom {
                        account: *account,
                        name: folder.name.as_str().into(),
                    };
                    item(Icon::Folder, &folder.label, view)
                        .id(format!("folder-{account}-{}", folder.name))
                }))
        });

        Sidebar::new()
            .header(header(self.on_toggle))
            .child(mailboxes)
            .children(folders)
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
