// No console window behind the app on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod accounts;
mod app;
mod config;
mod html;
mod i18n;
mod mail;
mod notifications;
mod state;
mod storage;
mod ui;

fn main() {
    app::run();
}
