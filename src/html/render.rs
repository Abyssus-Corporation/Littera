use std::sync::Arc;

use anyrender::render_to_buffer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{DocumentConfig, NodeId};
use blitz_html::HtmlDocument;
use blitz_paint::paint_scene;
use blitz_traits::{
    net::NetProvider,
    shell::{ColorScheme, Viewport},
};

use super::{compat::flatten_gradient_text, remote::RemoteImages};

/// Opaque BGRA pixels of a rendered document, cut into horizontal strips so that long
/// messages fit in GPU textures.
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    /// Top to bottom, each `STRIP_HEIGHT` rows except the last.
    pub strips: Vec<Vec<u8>>,
}

pub const STRIP_HEIGHT: u32 = 2048;

/// Limits on the bitmap. Longer emails are cut off (needs viewport-only painting).
const MAX_HEIGHT: u32 = 32_000;
const MAX_PIXELS: u32 = 40_000_000;
const MAX_WIDTH: u32 = 8192;

/// Wide messages are shrunk to fit, but not past this: beyond it they scroll sideways.
const MIN_FIT: f32 = 0.7;

/// Widest layout honoured before the content is simply cut.
const MAX_LAYOUT_WIDTH: f32 = 1600.0;

/// A loaded message. Drawing it again at another width skips parsing and image decoding.
pub struct Page {
    document: HtmlDocument,
    images: Option<Arc<RemoteImages>>,
    /// Turns points of the last bitmap into document coordinates.
    to_document: f32,
    selecting_from: Option<(NodeId, usize)>,
}

impl Page {
    /// Remote resources are only fetched with `load_images` (which is what tells senders
    /// the message was opened). Scripts are never executed.
    pub fn load(html: &str, load_images: bool) -> Self {
        let images = load_images.then(|| Arc::new(RemoteImages::default()));
        let document = HtmlDocument::from_html(
            &flatten_gradient_text(html),
            DocumentConfig {
                net_provider: images.clone().map(|images| images as Arc<dyn NetProvider>),
                ..Default::default()
            },
        );
        Self {
            document,
            images,
            to_document: 1.0,
            selecting_from: None,
        }
    }

    fn layout(&mut self, width_px: u32, scale: f32) {
        // Email is authored for light backgrounds.
        let viewport = Viewport::new(width_px, 1, scale, ColorScheme::Light);
        self.document.set_viewport(viewport);
        self.document.resolve_at_frame_time();
    }

    /// The address of the link at a point of the last bitmap.
    pub fn link_at(&self, x: f32, y: f32) -> Option<String> {
        let (x, y) = (x * self.to_document, y * self.to_document);
        let mut node = self.document.get_node(self.document.hit(x, y)?.node_id);
        while let Some(current) = node {
            if let Some(element) = current.element_data()
                && &*element.name.local == "a"
            {
                return element
                    .attrs()
                    .iter()
                    .find(|a| &*a.name.local == "href")
                    .map(|a| a.value.to_string());
            }
            node = current.parent.and_then(|id| self.document.get_node(id));
        }
        None
    }

    fn text_position(&self, x: f32, y: f32) -> Option<(NodeId, usize)> {
        self.document
            .find_text_position(x * self.to_document, y * self.to_document)
    }

    /// Drops any selection and remembers where a new one would start.
    /// Returns `true` when there was a selection to remove from the screen.
    pub fn start_selection(&mut self, x: f32, y: f32) -> bool {
        let had = self.document.has_text_selection();
        self.document.clear_text_selection();
        self.selecting_from = self.text_position(x, y);
        had
    }

    /// Returns `true` when the selection changed.
    pub fn extend_selection(&mut self, x: f32, y: f32) -> bool {
        let (Some((from, start)), Some((to, end))) =
            (self.selecting_from, self.text_position(x, y))
        else {
            return false;
        };
        self.document.set_text_selection(from, start, to, end);
        true
    }

    pub fn selected_text(&self) -> Option<String> {
        self.document.get_selected_text()
    }

    /// Draws for a reader `width` points wide on a screen of density `scale`.
    ///
    /// Like a browser, `zoom` reflows content that can reflow. Content with a width of its
    /// own is shrunk to fit and then zoomed, becoming wider than the reader if need be.
    pub fn draw(&mut self, width: f32, scale: f32, zoom: f32) -> Option<Bitmap> {
        let mut width_px = (width * scale).round() as u32;
        if width_px == 0 {
            return None;
        }

        let mut paint_scale = scale * zoom;
        self.layout(width_px, paint_scale);
        if let Some(images) = self.images.clone() {
            // A few rounds: a stylesheet can ask for more resources.
            for _ in 0..3 {
                if !images.fetch_pending() {
                    break;
                }
                self.document.resolve_at_frame_time();
            }
        }

        // Blitz reports overflow in device pixels.
        let overflow = self.document.root_element().scrollable_overflow().width() as f32;
        let natural_width = overflow / paint_scale;
        if natural_width > width / zoom + 1.0 {
            let natural_width = natural_width.min(MAX_LAYOUT_WIDTH);
            let fit = (width / natural_width).clamp(MIN_FIT, 1.0);
            paint_scale = scale * fit * zoom;
            width_px = ((natural_width * paint_scale).round() as u32).min(MAX_WIDTH);
            self.layout(width_px, paint_scale);
        }
        // The bitmap is `scale` pixels per point, the document `paint_scale` per unit.
        self.to_document = scale / paint_scale;
        let scale = paint_scale;

        let document = &mut self.document;
        let content_height = document.root_element().final_layout().size.height;
        let max_height = MAX_HEIGHT.min(MAX_PIXELS / width_px);
        let height_px = ((content_height * scale).ceil() as u32).clamp(1, max_height);

        let mut pixels = render_to_buffer::<VelloCpuImageRenderer, _>(
            |scene| paint_scene(scene, document, f64::from(scale), width_px, height_px, 0, 0),
            width_px,
            height_px,
        );

        // Premultiplied RGBA over a white page, swapped to the BGRA order GPUI expects.
        for pixel in pixels.chunks_exact_mut(4) {
            let background = 255 - pixel[3];
            for channel in &mut pixel[..3] {
                *channel = channel.saturating_add(background);
            }
            pixel[3] = 255;
            pixel.swap(0, 2);
        }

        let strip = width_px as usize * 4 * STRIP_HEIGHT as usize;
        Some(Bitmap {
            width: width_px,
            height: height_px,
            strips: pixels.chunks(strip).map(<[u8]>::to_vec).collect(),
        })
    }
}
