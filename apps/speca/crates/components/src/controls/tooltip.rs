use gpui::{App, Div, ElementId, Stateful, Window, prelude::*};
use std::{cell::Cell, rc::Rc};

use super::popover::Trigger;
use crate::{OverlaySide, Placement, Popover, Theme};

pub struct Tooltip(Popover);

impl Tooltip {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: Stateful<Div>,
        content: impl IntoElement,
    ) -> Self {
        Self(Popover::new(id, trigger, content).placement(Placement::new(OverlaySide::Top)))
    }

    pub fn placement(self, placement: Placement) -> Self {
        Self(self.0.placement(placement))
    }

    /// Show the tooltip when a child has focus, without adding another tab stop.
    pub fn for_child(mut self) -> Self {
        self.0.child_focus = true;
        self
    }

    pub fn pinned(self, pinned: bool) -> Self {
        Self(self.0.pinned(pinned))
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.0.render_trigger(Trigger::Tooltip, theme, window, cx)
    }
}

pub(super) fn pointer(
    target: Rc<Cell<gpui::Bounds<gpui::Pixels>>>,
    theme: Theme,
) -> impl IntoElement {
    use gpui::{PathBuilder, canvas, point, px};
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let target = target.get();
            let center = target.center();
            let delta = px(5.)
                .min(bounds.size.width * 0.5)
                .min(bounds.size.height * 0.5);
            let (origin, base, tip) =
                if bounds.right() <= target.left() || bounds.left() >= target.right() {
                    let left = bounds.right() <= target.left();
                    let y = center
                        .y
                        .clamp(bounds.top() + delta, bounds.bottom() - delta);
                    (
                        point(if left { bounds.right() } else { bounds.left() }, y),
                        point(px(0.), delta),
                        point(if left { delta } else { -delta }, px(0.)),
                    )
                } else {
                    let above = bounds.bottom() <= target.top();
                    let x = center
                        .x
                        .clamp(bounds.left() + delta, bounds.right() - delta);
                    (
                        point(x, if above { bounds.bottom() } else { bounds.top() }),
                        point(delta, px(0.)),
                        point(px(0.), if above { delta } else { -delta }),
                    )
                };
            let mut path = PathBuilder::fill();
            path.move_to(origin - base);
            // The exposed corner of the rotated arrow has a 2px radius.
            let tangent = 2_f32.sqrt() / 5.;
            let center = origin + tip * (1. - tangent);
            path.line_to(center - base * tangent);
            path.curve_to(center + base * tangent, origin + tip);
            path.line_to(origin + base);
            path.line_to(origin - base);
            if let Ok(path) = path.build() {
                window.paint_path(path, theme.foreground);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
