use gpui::{App, ImageSource, RenderOnce, Window, div, img, prelude::*, px, white};

use super::HtmlImage;

/// The rendered HTML email on its white page.
#[derive(IntoElement)]
pub struct HtmlBody {
    html: HtmlImage,
}

impl HtmlBody {
    pub fn new(html: HtmlImage) -> Self {
        Self { html }
    }
}

impl RenderOnce for HtmlBody {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex_none()
            .w(px(self.html.width))
            .h(px(self.html.height))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(white())
            .child(
                img(ImageSource::Render(self.html.image))
                    .w(px(self.html.width))
                    .h(px(self.html.height))
                    .rounded(px(10.)),
            )
    }
}
