//! One thread per open message: it owns the document and redraws it on request.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, mpsc},
    thread,
};

use super::render::{Bitmap, Page};

/// What to draw for.
#[derive(Clone, Copy)]
pub struct Request {
    /// Reader width in points.
    pub width: f32,
    /// Screen density.
    pub scale: f32,
    pub zoom: f32,
}

/// The answer to a request. `bitmap` is `None` when the message cannot be drawn.
pub struct Drawing {
    pub bitmap: Option<Bitmap>,
    pub request: Request,
}

/// Dropping it ends the thread once any drawing in progress finishes.
pub struct RenderThread {
    requests: mpsc::Sender<Request>,
}

impl RenderThread {
    pub fn spawn(
        html: Arc<str>,
        load_images: bool,
    ) -> (Self, async_channel::Receiver<Drawing>) {
        let (requests, incoming) = mpsc::channel::<Request>();
        let (results, receiver) = async_channel::unbounded();

        let spawned = thread::Builder::new()
            .name("html".into())
            .spawn(move || {
                let mut page = None;
                while let Ok(mut request) = incoming.recv() {
                    // Only the newest size matters; skip the ones passed during a resize.
                    while let Ok(newer) = incoming.try_recv() {
                        request = newer;
                    }
                    // Mail is untrusted input to a young renderer: a panic here must not
                    // take the app down.
                    let bitmap = catch_unwind(AssertUnwindSafe(|| {
                        page.get_or_insert_with(|| Page::load(&html, load_images))
                            .draw(request.width, request.scale, request.zoom)
                    }))
                    .ok()
                    .flatten();
                    let failed = bitmap.is_none();
                    if results.send_blocking(Drawing { bitmap, request }).is_err() || failed {
                        break;
                    }
                }
            });
        if let Err(error) = spawned {
            eprintln!("could not start the HTML thread: {error}");
        }

        (Self { requests }, receiver)
    }

    pub fn draw(&self, request: Request) {
        // A thread that stopped has already reported the failure.
        let _ = self.requests.send(request);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redraws_the_same_document_at_new_widths() {
        let html = r#"<div style="width:900px;height:20px">wide</div><p>text</p>"#;
        let (thread, drawings) = RenderThread::spawn(html.into(), false);

        let size_at = |width: f32, zoom: f32| {
            thread.draw(Request {
                width,
                scale: 2.0,
                zoom,
            });
            let bitmap = drawings.recv_blocking().unwrap().bitmap.unwrap();
            (bitmap.width, f64::from(bitmap.height))
        };
        // Wide enough: drawn at the screen scale.
        let (width, full) = size_at(1000.0, 1.0);
        assert_eq!(width, 2000);
        // A little too narrow: shrunk to fit.
        assert_eq!(size_at(800.0, 1.0).0, 1600);
        // Far too narrow: shrinking stops and the page stays wider than the reader.
        let (width, height) = size_at(400.0, 1.0);
        assert!(width > 800, "{width}");
        assert!(height / full < 0.85);
        // Zooming a fixed-width page widens it.
        assert!(size_at(1000.0, 2.0).0 > 2000);
    }
}
