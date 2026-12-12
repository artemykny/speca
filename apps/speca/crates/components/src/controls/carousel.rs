use super::Listener;
use crate::{Button, ButtonSize, ButtonVariant, Icon, Orientation, Theme};
use gpui::{
    AnyElement, App, Div, ElementId, MouseButton, Pixels, Role, Stateful, Window, div, prelude::*,
    px,
};
use std::rc::Rc;

pub struct Carousel {
    id: ElementId,
    current: usize,
    items: Vec<AnyElement>,
    orientation: Orientation,
    on_select: Option<Rc<Listener<usize>>>,
}

impl ParentElement for Carousel {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(items);
    }
}

impl Carousel {
    pub fn new(id: impl Into<ElementId>, current: usize) -> Self {
        Self {
            id: id.into(),
            current,
            items: vec![],
            orientation: Orientation::Horizontal,
            on_select: None,
        }
    }

    pub fn orientation(mut self, value: Orientation) -> Self {
        self.orientation = value;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let vertical = self.orientation == Orientation::Vertical;
        let count = self.items.len();
        let last = count.saturating_sub(1);
        let current = self.current.min(last);
        let next = (current + 1).min(last);
        let prev = current.saturating_sub(1);
        let handles = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            [(); 2].map(|_| cx.focus_handle().tab_index(0).tab_stop(true))
        });
        let [prev_focus, next_focus] = handles.read(cx).clone();
        // Keep focus on an enabled arrow when the focused one reaches its limit.
        if last > 0 {
            if current == last && next_focus.is_focused(window) {
                window.focus(&prev_focus, cx);
            } else if current == 0 && prev_focus.is_focused(window) {
                window.focus(&next_focus, cx);
            }
        }
        let arrow = |forward: bool| {
            let (id, label, target, icon) = if forward {
                (
                    "next",
                    "Next slide",
                    next,
                    if vertical {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                )
            } else {
                (
                    "prev",
                    "Previous slide",
                    prev,
                    if vertical {
                        Icon::ChevronUp
                    } else {
                        Icon::ChevronLeft
                    },
                )
            };
            let select = self.on_select.clone();
            Button::new(id, label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::IconSmall)
                .icon(icon)
                .disabled(current == target)
                .on_click(move |_, w, cx| {
                    if let Some(h) = &select {
                        h(&target, w, cx)
                    }
                })
                .render(t)
                .when(current != target, |s| {
                    s.track_focus(if forward { &next_focus } else { &prev_focus })
                })
        };
        let start = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Pixels>);
        let down = start.clone();
        let swipe = self.on_select.clone();
        let slide = div()
            .id("slide")
            .role(Role::Group)
            .aria_label(format!(
                "{} of {count}",
                if count == 0 { 0 } else { current + 1 }
            ))
            .overflow_hidden()
            .children(self.items.into_iter().nth(current))
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                down.update(cx, |state, _| {
                    *state = Some(if vertical {
                        event.position.y
                    } else {
                        event.position.x
                    })
                });
            });
        let finish = move |event: &gpui::MouseUpEvent, w: &mut Window, cx: &mut App| {
            if let Some(position) = start.update(cx, |state, _| state.take()) {
                let delta = (if vertical {
                    event.position.y
                } else {
                    event.position.x
                }) - position;
                let target = if delta < px(0.) { next } else { prev };
                if delta.abs() >= px(24.)
                    && target != current
                    && let Some(h) = &swipe
                {
                    h(&target, w, cx);
                }
            }
        };
        div()
            .id(self.id)
            .role(Role::Region)
            .focusable()
            .flex()
            .items_center()
            .gap_5()
            .when(vertical, |s| s.flex_col())
            .when_some(self.on_select.clone(), |s, h| {
                s.on_key_down(move |event, w, cx| {
                    let target = match event.keystroke.key.as_str() {
                        "left" => prev,
                        "right" => next,
                        "up" if vertical => prev,
                        "down" if vertical => next,
                        "home" => 0,
                        "end" => last,
                        _ => return,
                    };
                    if current != target {
                        h(&target, w, cx);
                    }
                    cx.stop_propagation();
                })
            })
            .child(arrow(false))
            .child(
                slide
                    .on_mouse_up(MouseButton::Left, finish.clone())
                    .on_mouse_up_out(MouseButton::Left, finish),
            )
            .child(arrow(true))
    }
}
