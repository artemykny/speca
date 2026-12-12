use super::Listener;
use crate::{Orientation, Theme};
use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, Div, ElementId, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Role, Stateful, Window, canvas, div, prelude::*, px, relative,
};
use std::rc::Rc;

pub struct Resizable {
    id: ElementId,
    fraction: f32,
    orientation: Orientation,
    min: f32,
    max: f32,
    grip: bool,
    first: AnyElement,
    second: AnyElement,
    on_resize: Option<Rc<Listener<f32>>>,
}

struct SplitState {
    initial: f32,
    drag: Option<(Pixels, f32)>,
}

impl Resizable {
    /// The split is the fraction of the available space occupied by the first panel.
    pub fn new(
        id: impl Into<ElementId>,
        fraction: f32,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            fraction,
            orientation: Orientation::Horizontal,
            min: 0.,
            max: 1.,
            grip: false,
            first: first.into_any_element(),
            second: second.into_any_element(),
            on_resize: None,
        }
    }

    pub fn orientation(mut self, value: Orientation) -> Self {
        self.orientation = value;
        self
    }

    pub fn minimums(mut self, first: f32, second: f32) -> Self {
        self.min = first.clamp(0., 1.);
        self.max = (1. - second).clamp(self.min, 1.);
        self
    }

    pub fn grip(mut self, visible: bool) -> Self {
        self.grip = visible;
        self
    }

    pub fn on_resize(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }

    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let vertical = self.orientation == Orientation::Vertical;
        let (min, max) = (self.min, self.max);
        let fraction = self.fraction.clamp(min, max);
        let moving = window.use_keyed_state(self.id.clone(), cx, |_, _| SplitState {
            initial: fraction,
            drag: None,
        });
        let start = moving.clone();
        let change = self.on_resize.clone();
        let grip = div()
            .id("divider")
            .role(Role::Splitter)
            .tab_index(0)
            .aria_label("Resize panels")
            .aria_numeric_value((fraction * 100.).into())
            .aria_min_numeric_value((min * 100.).into())
            .aria_max_numeric_value((max * 100.).into())
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .when_else(
                vertical,
                |s| {
                    s.h(px(12.))
                        .w_full()
                        .mt(px(-6.))
                        .top(relative(fraction))
                        .cursor(CursorStyle::ResizeUpDown)
                },
                |s| {
                    s.w(px(12.))
                        .h_full()
                        .ml(px(-6.))
                        .left(relative(fraction))
                        .cursor(CursorStyle::ResizeLeftRight)
                },
            )
            .focus_visible(|s| {
                if vertical {
                    s.h(px(3.)).mt(px(-1.5)).bg(t.ring)
                } else {
                    s.w(px(3.)).ml(px(-1.5)).bg(t.ring)
                }
            })
            .child(div().bg(t.border).when_else(
                vertical,
                |s| s.h_px().w_full(),
                |s| s.w_px().h_full(),
            ))
            .when(self.grip, |s| {
                s.child(div().absolute().rounded_full().bg(t.border).when_else(
                    vertical,
                    |s| s.h(px(4.)).w(px(24.)),
                    |s| s.w(px(4.)).h(px(24.)),
                ))
            })
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let position = if vertical {
                    event.position.y
                } else {
                    event.position.x
                };
                start.update(cx, |state, _| state.drag = Some((position, fraction)));
            })
            .when_some(change, |s, change| {
                let reset = change.clone();
                let initial = moving.read(cx).initial;
                s.on_click(move |event, w, cx| {
                    if event.click_count() == 2 {
                        reset(&initial.clamp(min, max), w, cx);
                    }
                })
                .on_key_down(move |event, w, cx| {
                    let next = match event.keystroke.key.as_str() {
                        "left" if !vertical => fraction - 0.05,
                        "right" if !vertical => fraction + 0.05,
                        "up" if vertical => fraction - 0.05,
                        "down" if vertical => fraction + 0.05,
                        "home" => min,
                        "end" => max,
                        _ => return,
                    };
                    change(&next.clamp(min, max), w, cx);
                    cx.stop_propagation();
                })
            });
        div()
            .id(self.id)
            .flex()
            .relative()
            .overflow_hidden()
            .when(vertical, |s| s.flex_col())
            .child(
                div()
                    .flex_none()
                    .overflow_hidden()
                    .when_else(
                        vertical,
                        |s| s.h(relative(fraction)).w_full(),
                        |s| s.w(relative(fraction)).h_full(),
                    )
                    .child(self.first),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.second),
            )
            .child(grip)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let drag = moving.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, w, cx| {
                            if phase == DispatchPhase::Capture
                                && event.pressed_button == Some(MouseButton::Left)
                                && let Some((origin, start)) = drag.read(cx).drag
                                && let Some(change) = &self.on_resize
                            {
                                let (position, length) = if vertical {
                                    (event.position.y, bounds.size.height)
                                } else {
                                    (event.position.x, bounds.size.width)
                                };
                                let delta = (position - origin) / (length - px(1.)).max(px(1.));
                                change(&(start + delta).clamp(min, max), w, cx);
                            }
                        });
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && moving.read(cx).drag.is_some()
                            {
                                moving.update(cx, |state, _| state.drag = None);
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
    }
}
