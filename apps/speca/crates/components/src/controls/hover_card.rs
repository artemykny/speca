use gpui::{App, Div, ElementId, Stateful, Window, prelude::*};

use super::popover::Trigger;
use crate::{OverlaySide, Placement, Popover, Theme};

pub struct HoverCard(Popover);

impl HoverCard {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: Stateful<Div>,
        content: impl IntoElement,
    ) -> Self {
        let placement = Placement {
            align_offset: 4.,
            ..Placement::new(OverlaySide::Bottom)
        };
        Self(Popover::new(id, trigger, content).placement(placement))
    }

    pub fn placement(self, placement: Placement) -> Self {
        Self(self.0.placement(placement))
    }

    pub fn pinned(self, pinned: bool) -> Self {
        Self(self.0.pinned(pinned))
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.0.render_trigger(Trigger::Hover, theme, window, cx)
    }
}
