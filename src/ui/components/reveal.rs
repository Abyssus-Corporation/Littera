use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ParentElement, RenderOnce, Window, div, ease_out_quint,
    prelude::*, px, ElementId,
};

/// Animated open/close of a column: width (and the gap next to it) slide between 0 and `width`.
///
/// The child is laid out at its full `width` and clipped, so its content does not reflow while
/// the column grows. Bump `epoch` on every toggle to restart the animation; `epoch == 0` means
/// "never toggled" and renders the resting state without animating.
#[derive(IntoElement)]
pub struct Reveal {
    name: &'static str,
    open: bool,
    epoch: usize,
    width: f32,
    gap: f32,
    gap_after: bool,
    child: Option<AnyElement>,
}

impl Reveal {
    const DURATION_MS: u64 = 220;

    pub fn new(name: &'static str, open: bool, epoch: usize, width: f32) -> Self {
        Self {
            name,
            open,
            epoch,
            width,
            gap: 8.0,
            gap_after: false,
            child: None,
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Put the gap after the column (for a leading column) instead of before it.
    pub fn gap_after(mut self) -> Self {
        self.gap_after = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

/// Applies the layout for a reveal progress `p` (0 = closed, 1 = open).
fn apply(el: gpui::Div, p: f32, width: f32, gap: f32, gap_after: bool) -> gpui::Div {
    let el = el.w(px(width * p)).when(p < 1.0, |d| d.overflow_hidden());
    if gap_after {
        el.mr(px(gap * p))
    } else {
        el.ml(px(gap * p))
    }
}

impl RenderOnce for Reveal {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            open,
            epoch,
            width,
            gap,
            gap_after,
            child,
        } = self;

        let base = div().flex_none().h_full().children(child);

        if epoch == 0 {
            let p = if open { 1.0 } else { 0.0 };
            return apply(base, p, width, gap, gap_after).into_any_element();
        }

        base.with_animation(
            ElementId::named_usize(name, epoch),
            Animation::new(Duration::from_millis(Self::DURATION_MS)).with_easing(ease_out_quint()),
            move |el, delta| {
                let p = if open { delta } else { 1.0 - delta };
                apply(el, p, width, gap, gap_after)
            },
        )
        .into_any_element()
    }
}
