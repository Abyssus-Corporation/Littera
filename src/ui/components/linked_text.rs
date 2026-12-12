use gpui::{
    App, ElementId, HighlightStyle, InteractiveText, RenderOnce, StyledText, UnderlineStyle,
    Window, prelude::*, px,
};

use crate::ui::{links, theme::Theme};

/// A paragraph of plain text whose addresses can be clicked.
#[derive(IntoElement)]
pub struct LinkedText {
    id: ElementId,
    text: String,
}

impl LinkedText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}

impl RenderOnce for LinkedText {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = HighlightStyle {
            color: Some(cx.global::<Theme>().accent.into()),
            underline: Some(UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            }),
            ..Default::default()
        };
        let ranges = links::find(&self.text);
        let targets: Vec<String> = ranges.iter().map(|r| self.text[r.clone()].into()).collect();
        let highlights: Vec<_> = ranges.iter().map(|r| (r.clone(), style)).collect();

        InteractiveText::new(
            self.id,
            StyledText::new(self.text).with_highlights(highlights),
        )
        .on_click(ranges, move |index, _, cx| links::open(&targets[index], cx))
    }
}
