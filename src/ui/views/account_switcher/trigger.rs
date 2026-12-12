use gpui::{App, FontWeight, RenderOnce, Window, div, prelude::*, px, svg};

use super::icon_badge;
use crate::{
    i18n::t,
    mail::models::{Account, AccountScope},
    ui::{
        components::avatar::Avatar,
        handler::Handler,
        icons::Icon,
        theme::{ROW_RADIUS, Theme},
    },
};

/// Sidebar footer row showing the current account context.
#[derive(IntoElement)]
pub struct AccountTrigger {
    /// `None` while every account is shown.
    account: Option<Account>,
    account_count: usize,
    open: bool,
    on_click: Handler,
}

impl AccountTrigger {
    pub fn new(
        accounts: &[Account],
        scope: AccountScope,
        open: bool,
        on_click: Handler,
    ) -> Self {
        Self {
            account: accounts.iter().find(|a| scope == AccountScope::Account(a.id)).cloned(),
            account_count: accounts.len(),
            open,
            on_click,
        }
    }
}

impl RenderOnce for AccountTrigger {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (border, hover, selection, muted) = (
            theme.border,
            theme.hover,
            theme.selection,
            theme.muted_foreground,
        );
        let on_click = self.on_click;

        let (badge, title, subtitle) = match self.account {
            Some(account) => (
                Avatar::new(account.name.clone()).size(26.).into_any_element(),
                account.name,
                account.email,
            ),
            None => (
                icon_badge(Icon::Layers, cx).into_any_element(),
                t().all_accounts.to_string(),
                (t().account_count)(self.account_count),
            ),
        };

        div()
            .flex()
            .flex_col()
            .px_2()
            .pb_2()
            .child(div().h(px(1.)).mx_2().mb_2().bg(border))
            .child(
                div()
                    .id("account-trigger")
                    .on_click(move |_, window, cx| on_click(window, cx))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(44.))
                    .pl(px(6.))
                    .pr(px(10.))
                    .rounded(px(ROW_RADIUS))
                    .cursor_pointer()
                    .when(self.open, |row| row.bg(selection))
                    .when(!self.open, |row| row.hover(move |row| row.bg(hover)))
                    .child(badge)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .line_height(px(17.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(11.))
                                    .line_height(px(15.))
                                    .text_color(muted)
                                    .child(subtitle),
                            ),
                    )
                    .child(
                        svg()
                            .path(Icon::ChevronsUpDown.asset_path())
                            .size(px(14.))
                            .flex_none()
                            .text_color(muted),
                    ),
            )
    }
}
