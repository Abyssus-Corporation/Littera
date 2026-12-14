//! Mail domain. Nothing here depends on the UI toolkit.
//!
//! - `models`: plain data
//! - `imap`: blocking protocol calls
//! - `parser`: raw MIME to models
//! - `engine`: one background thread per account, talking through channels

pub mod engine;
mod imap;
pub mod models;
pub mod parser;
pub mod smtp;
