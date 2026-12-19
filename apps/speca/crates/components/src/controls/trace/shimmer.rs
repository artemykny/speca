use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, DecorationRun, Element, ElementId,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, SharedString, StyledText, Window,
    prelude::*, px, white,
};
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn render(title: SharedString) -> AnyElement {
    Shimmer {
        text: StyledText::new(title),
        phase: 0.,
    }
    .with_animation(
        "activity",
        Animation::new(Duration::from_secs(2))
            .repeat_synced()
            .with_max_fps(30.),
        |label, phase| Shimmer { phase, ..label },
    )
    .into_any_element()
}

// Changing highlight ranges during shaping can move kerning boundaries.
// Let GPUI lay out plain text and vary only the paint decorations.
struct Shimmer {
    text: StyledText,
    phase: f32,
}

impl Element for Shimmer {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.text.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text.prepaint(id, inspector, bounds, state, window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.text.layout();
        let Some(line) = layout
            .line_layout_for_index(0)
            .filter(|line| line.len() == layout.len() && line.wrap_boundaries().is_empty())
        else {
            return self
                .text
                .paint(id, inspector, bounds, state, prepaint, window, cx);
        };

        let style = window.text_style();
        let line = &line.unwrapped_layout;
        let radius = (line.width * 0.65).clamp(px(28.), px(64.));
        let center = (line.width + radius * 2.) * self.phase - radius;
        // Use the visible text (including any ellipsis) and the original glyph advances.
        let mut glyphs = line.runs.iter().flat_map(|run| &run.glyphs).peekable();
        let mut left = px(0.);
        let decorations = layout
            .text()
            .grapheme_indices(true)
            .map(|(index, cluster)| {
                while glyphs
                    .next_if(|glyph| glyph.index < index + cluster.len())
                    .is_some()
                {}
                let right = glyphs.peek().map_or(line.width, |glyph| glyph.position.x);
                let distance = ((left + right) * 0.5 - center).abs() / radius;
                left = right;
                let strength = (1. - distance).max(0.);
                let eased = strength * strength * (3. - 2. * strength);
                DecorationRun {
                    len: cluster.len() as u32,
                    color: style.color.blend(white().opacity(0.42 * eased)),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }
            })
            .collect::<Vec<_>>();
        let _ = line.paint(
            bounds.origin,
            layout.line_height(),
            style.text_align,
            Some(bounds.size.width),
            &decorations,
            window,
            cx,
        );
    }
}
