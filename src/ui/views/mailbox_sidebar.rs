use gpui::{
    App, FontWeight, ParentElement, RenderOnce, Window, WindowControlArea, div, prelude::*, px,
    svg,
};

use crate::ui::{
    components::{
        icon_button::IconButton,
        sidebar::{Sidebar, SidebarGroup, SidebarItem},
    },
    handler::Handler,
    icons::Icon,
    theme::{CONTENT_EDGE, ROW_RADIUS, Theme},
};

/// The app's sidebar: mailbox navigation built from the generic `Sidebar` component.
#[derive(IntoElement)]
pub struct MailboxSidebar {
    on_toggle: Handler,
}

impl MailboxSidebar {
    pub fn new(on_toggle: Handler) -> Self {
        Self { on_toggle }
    }
}

impl RenderOnce for MailboxSidebar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Sidebar::new()
            .header(header(self.on_toggle))
            .child(
                SidebarGroup::new()
                    .child(SidebarItem::new(Icon::Inbox, "Inbox").count(12).active(true))
                    .child(SidebarItem::new(Icon::Star, "Starred"))
                    .child(SidebarItem::new(Icon::Send, "Sent"))
                    .child(SidebarItem::new(Icon::File, "Drafts").count(2))
                    .child(SidebarItem::new(Icon::Archive, "Archive"))
                    .child(SidebarItem::new(Icon::Trash, "Trash")),
            )
            .child(
                SidebarGroup::new()
                    .label("Folders")
                    .child(SidebarItem::new(Icon::Folder, "Work"))
                    .child(SidebarItem::new(Icon::Folder, "Personal")),
            )
            .footer(footer())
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

/// Account row. Placeholder until accounts exist.
fn footer() -> impl IntoElement {
    div().px_2().pb_2().child(AccountRow)
}

#[derive(IntoElement)]
struct AccountRow;

impl RenderOnce for AccountRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (border, hover, selection, muted) = (
            theme.border,
            theme.hover,
            theme.selection,
            theme.muted_foreground,
        );

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().h(px(1.)).mx_2().mb_1().bg(border))
            .child(
                div()
                    .id("account-row")
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(44.))
                    .pl(px(6.))
                    .pr(px(10.))
                    .rounded(px(ROW_RADIUS))
                    .cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .active(move |row| row.bg(selection))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .flex_none()
                            .rounded_full()
                            .bg(border)
                            .child(
                                svg()
                                    .path(Icon::User.asset_path())
                                    .size(px(14.))
                                    .text_color(muted),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(17.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Add account"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .line_height(px(15.))
                                    .text_color(muted)
                                    .child("Sign in to get started"),
                            ),
                    )
                    .child(
                        svg()
                            .path(Icon::ChevronsUpDown.asset_path())
                            .size(px(14.))
                            .text_color(muted),
                    ),
            )
    }
}
