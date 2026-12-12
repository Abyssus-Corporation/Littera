use std::{sync::Arc, time::Duration};

use gpui::{AppContext, Context, RenderImage, Task, Window};
use image::{Frame, RgbaImage};

use crate::{html, mail::models::Message};

/// A rendered HTML body and its size in logical points.
#[derive(Clone)]
pub struct HtmlImage {
    pub image: Arc<RenderImage>,
    pub width: f32,
    pub height: f32,
}

/// What the reader can show for the current message.
#[derive(Clone)]
pub enum HtmlView {
    /// The message has no HTML part.
    Absent,
    /// First render still running.
    Loading,
    Ready(HtmlImage),
}

/// What a bitmap was drawn for.
#[derive(Clone, Copy, PartialEq)]
struct Key {
    message: u32,
    width: u32,
    scale_percent: u32,
}

/// Renders HTML bodies off the UI thread and keeps the last one.
#[derive(Default)]
pub struct HtmlCache {
    shown: Option<(Key, HtmlImage)>,
    /// Render in flight. Replacing it drops the task, which discards its result.
    pending: Option<(Key, Task<()>)>,
}

impl HtmlCache {
    /// How long the width must hold still before redrawing, so live resizing stays smooth.
    const RESIZE_DEBOUNCE: Duration = Duration::from_millis(150);

    /// Never blocks: returns what is available now and schedules a render when it is stale.
    /// `access` finds this cache inside the owning view once the render finishes.
    pub fn get<V: 'static>(
        &mut self,
        message: Option<&Message>,
        width: f32,
        access: fn(&mut V) -> &mut HtmlCache,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> HtmlView {
        let Some((message, source)) = message.and_then(|m| Some((m.id, m.html.as_ref()?))) else {
            return HtmlView::Absent;
        };
        let scale = window.scale_factor();
        let key = Key {
            message,
            width: width as u32,
            scale_percent: (scale * 100.0) as u32,
        };

        // While resizing, the previous bitmap of the same message stays on screen.
        let current = self
            .shown
            .as_ref()
            .filter(|(shown, _)| shown.message == message);
        let view = match current {
            Some((_, image)) => HtmlView::Ready(image.clone()),
            None => HtmlView::Loading,
        };

        if current.is_some_and(|(shown, _)| *shown == key) {
            self.pending = None;
        } else if self.pending.as_ref().is_none_or(|(pending, _)| *pending != key) {
            let delay = current.map(|_| Self::RESIZE_DEBOUNCE);
            let source = source.clone();
            let task = cx.spawn_in(window, async move |view, cx| {
                if let Some(delay) = delay {
                    cx.background_executor().timer(delay).await;
                }
                let bitmap = cx
                    .background_spawn(async move { html::render(&source, width, scale) })
                    .await;

                view.update_in(cx, |view, window, cx| {
                    let cache = access(view);
                    let image = bitmap.and_then(|bitmap| {
                        let (w, h) = (bitmap.width, bitmap.height);
                        // Already BGRA; `RgbaImage` is only the container GPUI takes.
                        let buffer = RgbaImage::from_raw(w, h, bitmap.pixels)?;
                        Some(HtmlImage {
                            image: Arc::new(RenderImage::new(vec![Frame::new(buffer)])),
                            width: w as f32 / scale,
                            height: h as f32 / scale,
                        })
                    });
                    if let Some(image) = image {
                        if let Some((_, old)) = cache.shown.replace((key, image)) {
                            cx.drop_image(old.image, Some(window));
                        }
                        cache.pending = None;
                        cx.notify();
                    }
                })
                .ok();
            });
            self.pending = Some((key, task));
        }

        view
    }
}
