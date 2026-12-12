use anyrender::render_to_buffer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::DocumentConfig;
use blitz_html::HtmlDocument;
use blitz_paint::paint_scene;
use blitz_traits::shell::{ColorScheme, Viewport};

/// Opaque BGRA pixels of a rendered document.
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Tallest bitmap produced, in pixels. Longer emails are cut off (needs tiling later).
const MAX_HEIGHT: u32 = 8192;

/// Lays out `html` at `width` logical points and paints it at `scale`.
///
/// No network provider is configured, so remote images, fonts and stylesheets are never
/// fetched (which also defeats tracking pixels). Scripts are not executed.
pub fn render(html: &str, width: f32, scale: f32) -> Option<Bitmap> {
    let width_px = (width * scale).round() as u32;
    if width_px == 0 {
        return None;
    }

    let mut document = HtmlDocument::from_html(
        html,
        DocumentConfig {
            // Email is authored for light backgrounds.
            viewport: Some(Viewport::new(width_px, 1, scale, ColorScheme::Light)),
            ..Default::default()
        },
    );
    document.resolve_at_frame_time();

    let content_height = document.root_element().final_layout().size.height;
    let height_px = ((content_height * scale).ceil() as u32).clamp(1, MAX_HEIGHT);

    let mut pixels = render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| {
            paint_scene(
                scene,
                &mut document,
                f64::from(scale),
                width_px,
                height_px,
                0,
                0,
            )
        },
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

    Some(Bitmap {
        width: width_px,
        height: height_px,
        pixels,
    })
}
