use std::sync::Arc;

use gpui::{App, RenderImage, Window};
use image::{Frame, RgbaImage};

use crate::{html, mail::models::Message};

/// A rendered HTML body and its size in logical points.
#[derive(Clone)]
pub struct HtmlImage {
    pub image: Arc<RenderImage>,
    pub width: f32,
    pub height: f32,
}

/// Keeps the last rendered body so it is only redrawn when message, width or scale change.
#[derive(Default)]
pub struct HtmlCache {
    entry: Option<((u32, u32, u32), HtmlImage)>,
}

impl HtmlCache {
    pub fn get(
        &mut self,
        message: Option<&Message>,
        width: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<HtmlImage> {
        let message = message?;
        let source = message.html.as_deref()?;
        let scale = window.scale_factor();
        let key = (message.id, width as u32, (scale * 100.0) as u32);

        if let Some((cached, image)) = &self.entry
            && *cached == key
        {
            return Some(image.clone());
        }

        let bitmap = html::render(source, width, scale)?;

        let (w, h) = (bitmap.width, bitmap.height);
        // The buffer is already BGRA; `RgbaImage` is only the container GPUI takes.
        let buffer = RgbaImage::from_raw(w, h, bitmap.pixels)?;
        let image = HtmlImage {
            image: Arc::new(RenderImage::new(vec![Frame::new(buffer)])),
            width: w as f32 / scale,
            height: h as f32 / scale,
        };

        if let Some((_, old)) = self.entry.replace((key, image.clone())) {
            cx.drop_image(old.image, Some(window));
        }
        Some(image)
    }
}
