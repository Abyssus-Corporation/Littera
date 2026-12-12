use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, CursorStyle, ImageSource, MouseButton, Pixels, Point, RenderOnce, Window, canvas,
    div, img, prelude::*, px, white,
};

use super::HtmlImage;
use crate::html::Pointer;

/// Receives what the pointer does over the page.
pub type PointerHandler = Rc<dyn Fn(Pointer, &mut Window, &mut App)>;

/// The rendered HTML email on its white page.
#[derive(IntoElement)]
pub struct HtmlBody {
    html: HtmlImage,
    width: f32,
    on_pointer: PointerHandler,
    over_link: bool,
}

impl HtmlBody {
    /// The bitmap is scaled to `width`, so it follows the window while being redrawn.
    pub fn new(html: HtmlImage, width: f32, on_pointer: PointerHandler, over_link: bool) -> Self {
        Self {
            html,
            width,
            on_pointer,
            over_link,
        }
    }
}

impl RenderOnce for HtmlBody {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let factor = self.width / self.html.drawn_for;
        let width = (self.html.width * factor).floor();
        let height = self.html.height * factor;
        let last = self.html.strips.len().saturating_sub(1);

        let strips = self
            .html
            .strips
            .iter()
            .enumerate()
            .map(|(i, (strip, tall))| {
                img(ImageSource::Render(strip.clone()))
                    .flex_none()
                    .w(px(width))
                    .h(px(tall * factor))
                    .when(i == 0, |s| s.rounded_t(px(10.)))
                    .when(i == last, |s| s.rounded_b(px(10.)))
            });
        // Where the page was last painted, to turn window positions into page points.
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let at = {
            let bounds = bounds.clone();
            move |position: Point<Pixels>| {
                let local = position - bounds.get().origin;
                (f32::from(local.x) / factor, f32::from(local.y) / factor)
            }
        };
        let on_leave = self.on_pointer.clone();
        let (on_move, on_press, on_release) = (
            self.on_pointer.clone(),
            self.on_pointer.clone(),
            self.on_pointer,
        );
        let (at_move, at_press, at_release) = (at.clone(), at.clone(), at);
        let measure = canvas(move |painted, _, _| bounds.set(painted), |_, _, _, _| {})
            .absolute()
            .size_full();

        let page = div()
            .id("html-page")
            .relative()
            .cursor(if self.over_link {
                CursorStyle::PointingHand
            } else {
                CursorStyle::IBeam
            })
            .on_hover(move |hovered, window, cx| {
                // Off the page there is no link to show.
                if !hovered {
                    on_leave(Pointer::Move { x: -1.0, y: -1.0 }, window, cx);
                }
            })
            .on_mouse_move(move |event, window, cx| {
                let (x, y) = at_move(event.position);
                let pointer = if event.pressed_button == Some(MouseButton::Left) {
                    Pointer::Drag { x, y }
                } else {
                    Pointer::Move { x, y }
                };
                on_move(pointer, window, cx);
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let (x, y) = at_press(event.position);
                on_press(Pointer::Press { x, y }, window, cx);
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                let (x, y) = at_release(event.position);
                on_release(Pointer::Release { x, y }, window, cx);
            })
            .flex()
            .flex_col()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(white())
            .children(strips)
            .child(measure);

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
