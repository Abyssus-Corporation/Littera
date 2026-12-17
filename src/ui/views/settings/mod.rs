//! Preferences, as a sheet with a section list on the left.

mod accounts;
mod sections;
mod widgets;

use std::rc::Rc;

use gpui::{
    AppContext, Context, Entity, EventEmitter, FontWeight, Window, div,
    prelude::*, px, svg,
};

use crate::{
    state::{MailState, Preferences},
    storage::cache,
    ui::{
        components::{icon_button::IconButton, panel::panel},
        icons::Icon,
        theme::{ROW_RADIUS, Theme},
    },
};
use accounts::{AccountForm, ClientIds};

pub enum SettingsEvent {
    Close,
    AddAccount,
    RemoveAccount(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    General,
    Accounts,
    Writing,
    Reading,
    Notifications,
    Shortcuts,
    Storage,
    About,
}

pub struct SettingsView {
    state: Entity<MailState>,
    section: Section,
    /// The account being edited.
    form: Option<AccountForm>,
    /// Bytes of cached mail, measured when the section is opened.
    cache_size: Option<u64>,
    client_ids: Option<ClientIds>,
}

impl EventEmitter<SettingsEvent> for SettingsView {}

impl SettingsView {
    pub fn new(state: Entity<MailState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        cx.observe_global::<Preferences>(|_, cx| cx.notify()).detach();
        Self {
            state,
            section: Section::General,
            form: None,
            cache_size: None,
            client_ids: None,
        }
    }

    fn open(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.form = None;
        self.client_ids = (section == Section::Accounts).then(|| ClientIds::new(cx));
        match section {
            Section::Storage => self.measure(cx),
            Section::Accounts | Section::Writing => {
                let first = self.state.read(cx).accounts().first().map(|a| a.id);
                if let Some(id) = first {
                    self.edit(id, cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn edit(&mut self, id: u32, cx: &mut Context<Self>) {
        let account = self.state.read(cx).account(id).cloned();
        self.form = account.map(|account| AccountForm::new(account, cx));
        cx.notify();
    }

    fn measure(&mut self, cx: &mut Context<Self>) {
        self.cache_size = None;
        let size = cx.background_spawn(async { cache::total_size() });
        cx.spawn(async move |this, cx| {
            let size = size.await;
            let _ = this.update(cx, |this, cx| {
                this.cache_size = Some(size);
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = crate::i18n::t();
        let theme = cx.global::<Theme>();
        let (muted, foreground, border, hover, selection, background) = (
            theme.muted_foreground,
            theme.foreground,
            theme.border,
            theme.hover,
            theme.selection,
            theme.background,
        );
        let sections = [
            (Section::General, Icon::Settings, strings.section_general, strings.blurb_general),
            (Section::Accounts, Icon::User, strings.section_accounts, strings.blurb_accounts),
            (Section::Writing, Icon::SquarePen, strings.section_writing, strings.blurb_writing),
            (Section::Reading, Icon::BookOpen, strings.section_reading, strings.blurb_reading),
            (Section::Notifications, Icon::Bell, strings.notifications, strings.blurb_notifications),
            (Section::Shortcuts, Icon::Keyboard, strings.section_shortcuts, strings.blurb_shortcuts),
            (Section::Storage, Icon::Database, strings.section_storage, strings.blurb_storage),
            (Section::About, Icon::Info, strings.section_about, strings.blurb_about),
        ];
        let (title, blurb) = sections
            .iter()
            .find(|(section, ..)| *section == self.section)
            .map_or(("", ""), |(.., label, blurb)| (*label, *blurb));
        let navigation = sections.map(|(section, icon, label, _)| {
            let active = section == self.section;
            div()
                .id(label)
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(px(32.))
                .px_2()
                .rounded(px(ROW_RADIUS))
                .text_size(px(13.))
                .cursor_pointer()
                .text_color(if active { foreground } else { muted })
                .when(active, |item| item.bg(selection))
                .when(!active, |item| {
                    item.hover(move |item| item.bg(hover).text_color(foreground))
                })
                .child(
                    svg()
                        .path(icon.asset_path())
                        .size(px(15.))
                        .text_color(if active { foreground } else { muted }),
                )
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.open(section, cx)))
        });
        let content = match self.section {
            Section::General => self.general(cx),
            Section::Accounts => self.accounts(cx),
            Section::Writing => self.writing(cx),
            Section::Reading => self.reading(cx),
            Section::Notifications => self.notifications(cx),
            Section::Shortcuts => self.shortcuts(cx),
            Section::Storage => self.storage(cx),
            Section::About => self.about(cx),
        };
        let view = cx.entity();
        let close = Rc::new(move |_: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |_, cx| cx.emit(SettingsEvent::Close))
        });

        let sheet = panel(cx)
            .rounded(px(18.))
            .bg(background)
            .shadow_lg()
            .w(px(940.))
            .max_w_full()
            .h(px(660.))
            .max_h_full()
            .flex_row()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap_0p5()
                    .w(px(210.))
                    .p_3()
                    .border_r_1()
                    .border_color(border)
                    .child(
                        div()
                            .px_2()
                            .pt_1()
                            .pb_3()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(strings.settings),
                    )
                    .children(navigation),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .id("settings-content")
                            .size_full()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_6()
                                    .max_w(px(640.))
                                    .px_8()
                                    .py_8()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_size(px(24.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(13.))
                                                    .text_color(muted)
                                                    .child(blurb),
                                            ),
                                    )
                                    .children(content),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_3()
                            .right_3()
                            .child(IconButton::new(Icon::X).on_click(close)),
                    ),
            );

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .child(div().absolute().size_full().occlude().bg(gpui::black().opacity(0.4)))
            .child(sheet)
    }
}
