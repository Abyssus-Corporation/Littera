// No console window behind the app on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod accounts;
mod app;
mod compose;
mod config;
mod html;
mod i18n;
mod mail;
mod notifications;
mod search;
mod state;
mod storage;
mod ui;
mod update;

fn main() {
    app::run();
}
