use gpui::{App, ImageSource, RenderOnce, Window, div, img, prelude::*, px, white};

use super::HtmlImage;

/// The rendered HTML email on its white page.
#[derive(IntoElement)]
pub struct HtmlBody {
    html: HtmlImage,
    width: f32,
}

impl HtmlBody {
    /// The bitmap is scaled to `width`, so it follows the window while being redrawn.
    pub fn new(html: HtmlImage, width: f32) -> Self {
        Self { html, width }
    }
}

impl RenderOnce for HtmlBody {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let factor = self.width / self.html.drawn_for;
        let width = (self.html.width * factor).floor();
        let height = self.html.height * factor;
        let last = self.html.strips.len().saturating_sub(1);

        let strips = self.html.strips.iter().enumerate().map(|(i, (strip, tall))| {
            img(ImageSource::Render(strip.clone()))
                .flex_none()
                .w(px(width))
                .h(px(tall * factor))
                .when(i == 0, |s| s.rounded_t(px(10.)))
                .when(i == last, |s| s.rounded_b(px(10.)))
        });
        let page = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(white())
            .children(strips);

        let mut scroller = div()
            .id("html-scroll")
            .flex()
            .flex_none()
            .w(px(self.width.floor()))
            .overflow_x_scroll()
            .child(page);
        // Otherwise the vertical wheel would pan sideways instead of scrolling the message.
        scroller.style().restrict_scroll_to_axis = Some(true);
        scroller
    }
}
