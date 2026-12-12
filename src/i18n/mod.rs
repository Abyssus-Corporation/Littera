//! User-facing interface text. Every string the UI shows comes from here.
//!
//! To add a language: create a file next to `en.rs` filling every field (the compiler
//! rejects missing ones) and return it from [`t`]. Mail content and user data are not
//! translated.

mod en;

pub struct Strings {
    pub inbox: &'static str,
    pub starred: &'static str,
    pub sent: &'static str,
    pub drafts: &'static str,
    pub archive: &'static str,
    pub trash: &'static str,
    pub spam: &'static str,
    pub notifications: &'static str,
    pub notifications_hint: &'static str,
    pub notifications_enabled: &'static str,
    pub sound: &'static str,
    pub sound_hint: &'static str,
    pub preview: &'static str,
    pub preview_hint: &'static str,
    pub background: &'static str,
    pub background_hint: &'static str,
    pub background_needs_bundle: &'static str,
    pub quit: &'static str,
    pub done: &'static str,
    pub folders: &'static str,
    pub search: &'static str,
    pub loading: &'static str,
    pub no_message_selected: &'static str,
    pub all_accounts: &'static str,
    pub add_account: &'static str,
    pub settings: &'static str,
    pub sign_out: &'static str,
    pub welcome_title: &'static str,
    pub welcome_subtitle: &'static str,
    pub add_account_subtitle: &'static str,
    pub name: &'static str,
    pub name_placeholder: &'static str,
    pub email: &'static str,
    pub email_placeholder: &'static str,
    pub password: &'static str,
    pub server: &'static str,
    pub server_placeholder: &'static str,
    pub port: &'static str,
    pub sign_in: &'static str,
    pub connecting: &'static str,
    pub cancel: &'static str,
    pub back: &'static str,
    pub app_password_hint: &'static str,
    pub oauth_hint: &'static str,
    pub missing_fields: &'static str,
    pub invalid_port: &'static str,
    pub error_connection: &'static str,
    pub error_tls: &'static str,
    pub error_rejected: &'static str,
    pub error_keychain: &'static str,
    pub error_protocol: &'static str,
    pub syncing: &'static str,
    pub images_blocked: &'static str,
    pub load_images: &'static str,
    pub empty_inbox: &'static str,
    pub no_subject: &'static str,
    pub yesterday: &'static str,
    /// Starting on Monday.
    pub weekdays: [&'static str; 7],
    pub months: [&'static str; 12],
    // Functions, so each language controls word order and plurals.
    pub new_messages: fn(usize) -> String,
    pub unread_count: fn(usize) -> String,
    pub account_count: fn(usize) -> String,
    pub sent_to_me: fn(&str) -> String,
    pub day_month: fn(u32, &str) -> String,
}

/// Strings of the active language. Only English for now.
pub fn t() -> &'static Strings {
    &en::STRINGS
}
