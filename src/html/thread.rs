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

/// A drawing. `bitmap` is `None` when the message cannot be drawn.
pub struct Drawing {
    pub bitmap: Option<Bitmap>,
    pub request: Request,
}

/// Something the pointer did over the page, in points of the last bitmap.
#[derive(Clone, Copy, Debug)]
pub enum Pointer {
    Move { x: f32, y: f32 },
    Press { x: f32, y: f32 },
    Drag { x: f32, y: f32 },
    Release { x: f32, y: f32 },
}

pub enum Input {
    Draw(Request),
    Pointer(Pointer),
    Copy,
}

pub enum Output {
    Drawn(Drawing),
    /// The link under the pointer, if any.
    Hover(Option<String>),
    /// A link was clicked.
    Open(String),
    Copied(String),
}

/// Pointer travel, in points, that turns a click into a selection.
const DRAG_THRESHOLD: f32 = 4.0;

/// Dropping it ends the thread once any drawing in progress finishes.
pub struct RenderThread {
    inputs: mpsc::Sender<Input>,
}

impl RenderThread {
    pub fn spawn(html: Arc<str>, load_images: bool) -> (Self, async_channel::Receiver<Output>) {
        let (inputs, incoming) = mpsc::channel::<Input>();
        let (outputs, receiver) = async_channel::unbounded();

        let spawned = thread::Builder::new().name("html".into()).spawn(move || {
            // Mail is untrusted input to a young renderer: a panic here must not
            // take the app down.
            let run = AssertUnwindSafe(|| serve(&html, load_images, &incoming, &outputs));
            if catch_unwind(run).is_err() {
                let request = Request {
                    width: 0.0,
                    scale: 1.0,
                    zoom: 1.0,
                };
                let _ = outputs.send_blocking(Output::Drawn(Drawing {
                    bitmap: None,
                    request,
                }));
            }
        });
        if let Err(error) = spawned {
            eprintln!("could not start the HTML thread: {error}");
        }

        (Self { inputs }, receiver)
    }

    pub fn send(&self, input: Input) {
        // A thread that stopped has already reported the failure.
        let _ = self.inputs.send(input);
    }
}

fn serve(
    html: &str,
    load_images: bool,
    incoming: &mpsc::Receiver<Input>,
    outputs: &async_channel::Sender<Output>,
) {
    let mut page = Page::load(html, load_images);
    let mut request = None;
    let mut pressed: Option<(f32, f32)> = None;
    let mut dragged = false;
    let mut hovered = None;

    while let Ok(first) = incoming.recv() {
        // Handle everything queued, then draw once: sizes passed during a resize and
        // positions passed during a drag are skipped.
        let mut redraw = false;
        for input in std::iter::once(first).chain(incoming.try_iter()) {
            let output = match input {
                Input::Draw(newer) => {
                    request = Some(newer);
                    redraw = true;
                    None
                }
                Input::Copy => page.selected_text().map(Output::Copied),
                Input::Pointer(Pointer::Press { x, y }) => {
                    pressed = Some((x, y));
                    dragged = false;
                    redraw |= page.start_selection(x, y);
                    None
                }
                Input::Pointer(Pointer::Drag { x, y }) => {
                    if let Some((px, py)) = pressed {
                        dragged |= (x - px).hypot(y - py) > DRAG_THRESHOLD;
                        if dragged {
                            redraw |= page.extend_selection(x, y);
                        }
                    }
                    None
                }
                Input::Pointer(Pointer::Release { x, y }) => {
                    let click = pressed.take().is_some() && !dragged;
                    click
                        .then(|| page.link_at(x, y))
                        .flatten()
                        .map(Output::Open)
                }
                Input::Pointer(Pointer::Move { x, y }) => {
                    let link = page.link_at(x, y);
                    (link != hovered).then(|| {
                        hovered = link.clone();
                        Output::Hover(link)
                    })
                }
            };
            if let Some(output) = output
                && outputs.send_blocking(output).is_err()
            {
                return;
            }
        }

        if redraw && let Some(request) = request {
            let bitmap = page.draw(request.width, request.scale, request.zoom);
            let failed = bitmap.is_none();
            let drawing = Output::Drawn(Drawing { bitmap, request });
            if outputs.send_blocking(drawing).is_err() || failed {
                return;
            }
        }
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
            thread.send(Input::Draw(Request {
                width,
                scale: 2.0,
                zoom,
            }));
            let Ok(Output::Drawn(drawing)) = drawings.recv_blocking() else {
                panic!("expected a drawing");
            };
            let bitmap = drawing.bitmap.unwrap();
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

    #[test]
    fn links_are_clicked_and_text_is_selected() {
        let html = r#"<body style="margin:0;font-size:20px"><p style="margin:0">
            <a href="https://example.com/x">A rather long link to click</a></p>
            <p style="margin:0">plain words to select here</p></body>"#;
        let (thread, outputs) = RenderThread::spawn(html.into(), false);
        thread.send(Input::Draw(Request {
            width: 600.0,
            scale: 2.0,
            zoom: 1.0,
        }));
        assert!(matches!(outputs.recv_blocking(), Ok(Output::Drawn(_))));

        let point = |pointer| thread.send(Input::Pointer(pointer));
        point(Pointer::Press { x: 30.0, y: 12.0 });
        point(Pointer::Release { x: 30.0, y: 12.0 });
        let Ok(Output::Open(link)) = outputs.recv_blocking() else {
            panic!("the click should open the link");
        };
        assert_eq!(link, "https://example.com/x");

        let second_line = 36.0;
        point(Pointer::Press {
            x: 1.0,
            y: second_line,
        });
        point(Pointer::Drag {
            x: 500.0,
            y: second_line,
        });
        point(Pointer::Release {
            x: 500.0,
            y: second_line,
        });
        thread.send(Input::Copy);
        let copied = loop {
            match outputs.recv_blocking() {
                Ok(Output::Copied(text)) => break text,
                Ok(Output::Open(_)) => panic!("a drag is not a click"),
                Ok(_) => {}
                Err(_) => panic!("nothing was copied"),
            }
        };
        assert!(copied.contains("words to select"), "{copied:?}");
    }
}
