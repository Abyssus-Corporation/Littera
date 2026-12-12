use std::sync::Arc;

use gpui::{ClipboardItem, Context, RenderImage, Task, Window};
use image::{Frame, RgbaImage};

use crate::{
    html::{Drawing, Input, Output, Pointer, RenderThread, Request, STRIP_HEIGHT},
    mail::models::{Message, MessageId},
    ui::links,
};

/// A rendered HTML body and its size in logical points.
#[derive(Clone)]
pub struct HtmlImage {
    /// Top to bottom, with each strip's height.
    pub strips: Arc<[(Arc<RenderImage>, f32)]>,
    pub width: f32,
    pub height: f32,
    /// Reader width it was drawn for; wider than that means it scrolls sideways.
    pub drawn_for: f32,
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

/// The thread drawing the current message.
struct Session {
    message: MessageId,
    images: bool,
    thread: RenderThread,
    /// Last request: width in points, scale and zoom in percent.
    requested: (u32, u32, u32),
    _listener: Task<()>,
}

/// Draws HTML bodies off the UI thread and keeps the last bitmap.
#[derive(Default)]
pub struct HtmlCache {
    shown: Option<(MessageId, HtmlImage)>,
    session: Option<Session>,
    /// Message whose HTML could not be drawn; its plain text is shown instead.
    failed: Option<MessageId>,
    /// Link under the pointer.
    hover: Option<String>,
}

impl HtmlCache {
    /// Never blocks: returns what is available now and asks for a redraw when it is stale.
    /// `access` finds this cache inside the owning view once a drawing arrives.
    pub fn get<V: 'static>(
        &mut self,
        message: Option<&Message>,
        width: f32,
        images: bool,
        zoom: f32,
        access: fn(&mut V) -> &mut HtmlCache,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> HtmlView {
        let Some((message, source)) = message.and_then(|m| Some((m.id, m.html.as_ref()?))) else {
            return HtmlView::Absent;
        };
        if self.failed == Some(message) {
            return HtmlView::Absent;
        }

        let current = self
            .session
            .as_ref()
            .is_some_and(|s| s.message == message && s.images == images);
        if !current {
            let (thread, outputs) = RenderThread::spawn(source.clone(), images);
            self.hover = None;
            let listener = cx.spawn_in(window, async move |view, cx| {
                while let Ok(output) = outputs.recv().await {
                    let applied = view.update_in(cx, |view, window, cx| {
                        access(view).handle(message, output, window, cx);
                        cx.notify();
                    });
                    if applied.is_err() {
                        break;
                    }
                }
            });
            self.session = Some(Session {
                message,
                images,
                thread,
                requested: (0, 0, 0),
                _listener: listener,
            });
        }

        let scale = window.scale_factor();
        let size = (width as u32, (scale * 100.0) as u32, (zoom * 100.0) as u32);
        if let Some(session) = &mut self.session
            && session.requested != size
        {
            session.requested = size;
            session
                .thread
                .send(Input::Draw(Request { width, scale, zoom }));
        }

        // An older size of the same message is shown, stretched, until the new one arrives.
        match &self.shown {
            Some((shown, image)) if *shown == message => HtmlView::Ready(image.clone()),
            _ => HtmlView::Loading,
        }
    }

    pub fn hovered_link(&self) -> Option<&str> {
        self.hover.as_deref()
    }

    pub fn pointer(&self, pointer: Pointer) {
        if let Some(session) = &self.session {
            session.thread.send(Input::Pointer(pointer));
        }
    }

    /// Puts the selected text, if any, on the clipboard.
    pub fn copy(&self) {
        if let Some(session) = &self.session {
            session.thread.send(Input::Copy);
        }
    }

    fn handle<V>(
        &mut self,
        message: MessageId,
        output: Output,
        window: &mut Window,
        cx: &mut Context<V>,
    ) {
        match output {
            Output::Drawn(drawing) => self.apply(message, drawing, window, cx),
            Output::Hover(link) => self.hover = link,
            Output::Open(link) => links::open(&link, cx),
            Output::Copied(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
        }
    }

    fn apply<V>(
        &mut self,
        message: MessageId,
        drawing: Drawing,
        window: &mut Window,
        cx: &mut Context<V>,
    ) {
        let Request { width, scale, .. } = drawing.request;
        let image = drawing.bitmap.and_then(|bitmap| {
            let w = bitmap.width;
            let strips = bitmap
                .strips
                .into_iter()
                .map(|pixels| {
                    let rows = (pixels.len() / (w as usize * 4)) as u32;
                    debug_assert!(rows <= STRIP_HEIGHT);
                    // Already BGRA; `RgbaImage` is only the container GPUI takes.
                    let buffer = RgbaImage::from_raw(w, rows, pixels)?;
                    let image = Arc::new(RenderImage::new(vec![Frame::new(buffer)]));
                    Some((image, rows as f32 / scale))
                })
                .collect::<Option<Vec<_>>>()?;
            Some(HtmlImage {
                strips: strips.into(),
                width: w as f32 / scale,
                height: bitmap.height as f32 / scale,
                drawn_for: width,
            })
        });
        match image {
            Some(image) => {
                if let Some((_, old)) = self.shown.replace((message, image)) {
                    for (strip, _) in old.strips.iter() {
                        cx.drop_image(strip.clone(), Some(window));
                    }
                }
            }
            None => self.failed = Some(message),
        }
    }
}
