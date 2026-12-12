//! HTML email rendering, independent of the UI toolkit.

mod compat;
mod remote;
mod render;
mod thread;

pub use render::STRIP_HEIGHT;
pub use thread::{Drawing, Input, Output, Pointer, RenderThread, Request};
