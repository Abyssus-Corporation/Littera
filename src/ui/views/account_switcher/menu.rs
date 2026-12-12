use std::rc::Rc;

use gpui::{App, RenderOnce, Window, prelude::*};

use super::icon_badge;
use crate::{
    i18n::t,
    mail::models::{Account, AccountScope},
    ui::{
        components::{
            avatar::Avatar,
            menu::{MenuItem, menu_separator, menu_surface},
        },
        handler::Handler,
        icons::Icon,
    },
};

/// Called with the context the user picked.
pub type PickHandler = Rc<dyn Fn(AccountScope, &mut Window, &mut App)>;

/// The accounts to switch between, plus account and app actions.
#[derive(IntoElement)]
pub struct AccountMenu {
    accounts: Vec<Account>,
    scope: AccountScope,
    on_pick: PickHandler,
    on_add_account: Handler,
    on_settings: Handler,
    /// Present when the context names a single account.
    on_sign_out: Option<Handler>,
}

impl AccountMenu {
    pub fn new(
        accounts: Vec<Account>,
        scope: AccountScope,
        on_pick: PickHandler,
        on_add_account: Handler,
        on_settings: Handler,
    ) -> Self {
        Self {
            accounts,
            scope,
            on_pick,
            on_add_account,
            on_settings,
            on_sign_out: None,
        }
    }

    pub fn on_sign_out(mut self, handler: Option<Handler>) -> Self {
        self.on_sign_out = handler;
        self
    }
}

impl RenderOnce for AccountMenu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope;
        let pick = |target: AccountScope| -> Handler {
            let on_pick = self.on_pick.clone();
            Rc::new(move |window, cx| on_pick(target, window, cx))
        };

        let all = MenuItem::new(
            "all-accounts",
            icon_badge(Icon::Layers, cx),
            t().all_accounts,
            pick(AccountScope::All),
        )
        .detail((t().account_count)(self.accounts.len()))
        .checked(scope == AccountScope::All);

        let accounts = self.accounts.into_iter().map(|account| {
            let target = AccountScope::Account(account.id);
            MenuItem::new(
                account.email.clone(),
                Avatar::new(account.name.clone()).size(26.),
                account.name,
                pick(target),
            )
            .detail(account.email)
            .checked(scope == target)
        });

        menu_surface(cx)
            .child(all)
            .child(menu_separator(cx))
            .children(accounts)
            .child(menu_separator(cx))
            .child(MenuItem::new(
                "add-account",
                icon_badge(Icon::Plus, cx),
                t().add_account,
                self.on_add_account,
            ))
            .child(MenuItem::new(
                "settings",
                icon_badge(Icon::Settings, cx),
                t().settings,
                self.on_settings,
            ))
            .children(self.on_sign_out.map(|sign_out| {
                MenuItem::new(
                    "sign-out",
                    icon_badge(Icon::LogOut, cx),
                    t().sign_out,
                    sign_out,
                )
            }))
    }
}
