use super::dialog::Layout;
use crate::{Dialog, OverlaySide, Theme};
use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, Entity, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Role, Window, canvas, div, prelude::*, px,
};

pub struct Drawer {
    dialog: Dialog,
    side: OverlaySide,
    modal: bool,
    swipe_handle: bool,
    snap_points: Vec<f32>,
}

impl Drawer {
    pub fn new(dialog: Dialog) -> Self {
        Self {
            dialog,
            side: OverlaySide::Bottom,
            modal: true,
            swipe_handle: false,
            snap_points: Vec::new(),
        }
    }

    pub fn side(mut self, side: OverlaySide) -> Self {
        self.side = side;
        self
    }

    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn swipe_handle(mut self, visible: bool) -> Self {
        self.swipe_handle = visible;
        self
    }

    /// Fractional panel sizes, measured along the swipe axis.
    pub fn snap_points(mut self, points: impl IntoIterator<Item = f32>) -> Self {
        self.snap_points = points
            .into_iter()
            .filter(|v| v.is_finite() && *v > 0. && *v <= 1.)
            .collect();
        self.snap_points.sort_by(f32::total_cmp);
        self.snap_points.dedup();
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        let handle = (self.swipe_handle || !self.snap_points.is_empty()).then(|| {
            let state =
                window.use_keyed_state(self.dialog.id.clone(), cx, |_, _| DragState::default());
            DragHandle {
                state,
                points: self.snap_points,
            }
        });
        self.dialog.render_panel(
            Layout::Drawer {
                side: self.side,
                modal: self.modal,
                handle,
            },
            theme,
            window,
            cx,
        )
    }
}

#[derive(Default)]
struct DragState {
    origin: Option<Point<Pixels>>,
    movement: Pixels,
    index: usize,
}

pub(super) struct DragHandle {
    state: Entity<DragState>,
    points: Vec<f32>,
}

fn distance(side: OverlaySide, delta: Point<Pixels>) -> Pixels {
    match side {
        OverlaySide::Left => -delta.x,
        OverlaySide::Right => delta.x,
        OverlaySide::Top => -delta.y,
        OverlaySide::Bottom => delta.y,
    }
}

fn next_snap(index: usize, count: usize, movement: Pixels) -> Option<usize> {
    if movement > px(32.) {
        index.checked_sub(1)
    } else if movement < px(-32.) {
        Some((index + 1).min(count.saturating_sub(1)))
    } else {
        Some(index)
    }
}

impl DragHandle {
    pub(super) fn extent(&self, cx: &App, available: Pixels) -> Option<Pixels> {
        let state = self.state.read(cx);
        self.points
            .get(state.index)
            .map(|ratio| (available * *ratio - state.movement).clamp(px(0.), available))
    }

    pub(super) fn offset(&self, cx: &App) -> Pixels {
        if self.points.is_empty() {
            self.state.read(cx).movement.max(px(0.))
        } else {
            px(0.)
        }
    }

    pub(super) fn render(
        self,
        side: OverlaySide,
        theme: Theme,
        cancel: impl Fn(&mut Window, &mut App) + Clone + 'static,
    ) -> impl IntoElement {
        let start = self.state.clone();
        let count = self.points.len();
        let finish = {
            let state = self.state.clone();
            let cancel = cancel.clone();
            move |event: &MouseUpEvent, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    let Some(origin) = state.origin.take() else {
                        return;
                    };
                    let movement = distance(side, event.position - origin);
                    state.movement = px(0.);
                    if let Some(index) = next_snap(state.index, count, movement) {
                        state.index = index;
                    } else {
                        cancel(window, cx);
                    }
                    cx.notify();
                });
            }
        };
        div()
            .id("swipe")
            .role(Role::Button)
            .aria_label("Dismiss drawer")
            .debug_selector(|| "drawer-grip".into())
            .tab_index(0)
            .focus_visible(|s| s.bg(theme.ring.opacity(0.2)))
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::OpenHand)
            .when_else(
                side.horizontal(),
                |s| s.h_full().w(px(12.)).top_0(),
                |s| s.w_full().h(px(12.)).left_0(),
            )
            .map(|s| match side {
                OverlaySide::Bottom => s.top_0().items_end(),
                OverlaySide::Top => s.bottom_0().items_start(),
                OverlaySide::Left => s.right_0().justify_start(),
                OverlaySide::Right => s.left_0().justify_end(),
            })
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                start.update(cx, |state, _| state.origin = Some(event.position));
            })
            .on_key_down(move |event, w, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    cancel(w, cx);
                    cx.stop_propagation();
                }
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.pressed_button == Some(MouseButton::Left)
                                && let Some(origin) = self.state.read(cx).origin
                            {
                                self.state.update(cx, |state, cx| {
                                    state.movement = distance(side, event.position - origin);
                                    cx.notify();
                                });
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .on_mouse_up(MouseButton::Left, finish.clone())
            .on_mouse_up_out(MouseButton::Left, finish)
            .child(div().bg(theme.muted).rounded_full().when_else(
                side.horizontal(),
                |s| s.h(px(100.)).w(px(6.)),
                |s| s.w(px(100.)).h(px(6.)),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;

    #[test]
    fn only_a_swipe_towards_the_edge_dismisses() {
        let down = point(px(3.), px(60.));
        assert_eq!(next_snap(0, 0, distance(OverlaySide::Bottom, down)), None);
        assert_eq!(next_snap(0, 0, distance(OverlaySide::Top, down)), Some(0));
        assert_eq!(next_snap(0, 0, distance(OverlaySide::Right, down)), Some(0));
    }

    #[test]
    fn swiping_collapses_a_larger_snap_before_dismissal() {
        assert_eq!(next_snap(0, 2, px(-45.)), Some(1));
        assert_eq!(next_snap(1, 2, px(-45.)), Some(1));
        assert_eq!(next_snap(1, 2, px(45.)), Some(0));
        assert_eq!(next_snap(0, 2, px(45.)), None);
    }
}
