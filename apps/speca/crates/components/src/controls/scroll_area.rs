use crate::{Orientation, Theme};
use gpui::{
    AnyElement, App, DispatchPhase, Div, ElementId, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, Role, ScrollHandle, Stateful, Window, canvas, div, prelude::*, px,
};

pub struct ScrollArea {
    id: ElementId,
    handle: ScrollHandle,
    orientation: Orientation,
    auto_hide: bool,
    children: Vec<AnyElement>,
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Metrics {
    length: Pixels,
    max: Pixels,
    offset: Pixels,
}

impl Metrics {
    fn read(handle: &ScrollHandle, vertical: bool) -> Self {
        let size = handle.bounds().size;
        let max = handle.max_offset();
        let offset = handle.offset();
        if vertical {
            Self {
                length: size.height,
                max: max.y,
                offset: -offset.y,
            }
        } else {
            Self {
                length: size.width,
                max: max.x,
                offset: -offset.x,
            }
        }
    }

    fn thumb(self) -> (Pixels, Pixels) {
        if self.max <= px(0.) {
            return (px(0.), self.length);
        }
        let track = (self.length - px(2.)).max(px(0.));
        let length = (track * (self.length / (self.length + self.max)))
            .max(px(20.))
            .min(track);
        (
            px(1.) + (track - length) * (self.offset / self.max).clamp(0., 1.),
            length,
        )
    }
}

fn scroll(handle: &ScrollHandle, vertical: bool, offset: Pixels, window: &mut Window) {
    let mut point = handle.offset();
    let max = handle.max_offset();
    if vertical {
        point.y = -offset.clamp(px(0.), max.y)
    } else {
        point.x = -offset.clamp(px(0.), max.x)
    }
    handle.set_offset(point);
    window.refresh();
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            orientation: Orientation::Vertical,
            auto_hide: false,
            children: vec![],
        }
    }

    pub fn orientation(mut self, value: Orientation) -> Self {
        self.orientation = value;
        self
    }

    pub fn auto_hide(mut self, value: bool) -> Self {
        self.auto_hide = value;
        self
    }

    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let vertical = self.orientation == Orientation::Vertical;
        let handle = self.handle;
        let metrics = Metrics::read(&handle, vertical);
        let drag = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Pixels>);
        let press = drag.clone();
        let (position, length) = metrics.thumb();
        let keys = handle.clone();
        let viewport = div()
            .id("viewport")
            .size_full()
            .when_else(
                vertical,
                |s| s.overflow_y_scroll(),
                |s| s.overflow_x_scroll(),
            )
            .track_scroll(&handle)
            .children(self.children);
        let watch = handle.clone();
        div()
            .id(self.id)
            .role(Role::ScrollView)
            .group("scroll-area")
            .relative()
            .tab_index(0)
            .overflow_hidden()
            .focus_visible(|s| s.bg(t.background).shadow(vec![t.focus_ring(0.5)]))
            .on_key_down(move |e, w, cx| {
                let m = Metrics::read(&keys, vertical);
                let next = match e.keystroke.key.as_str() {
                    "home" => px(0.),
                    "end" => m.max,
                    "pageup" => m.offset - m.length,
                    "pagedown" => m.offset + m.length,
                    "up" if vertical => m.offset - px(32.),
                    "down" if vertical => m.offset + px(32.),
                    "left" if !vertical => m.offset - px(32.),
                    "right" if !vertical => m.offset + px(32.),
                    _ => return,
                };
                scroll(&keys, vertical, next, w);
                cx.stop_propagation();
            })
            .child(viewport)
            .when(metrics.max > px(0.), |s| {
                s.child(
                    div()
                        .id("thumb")
                        .role(Role::ScrollBar)
                        .absolute()
                        .bg(t.border)
                        .rounded_full()
                        .when(self.auto_hide && drag.read(cx).is_none(), |s| {
                            s.opacity(0.).group_hover("scroll-area", |s| s.opacity(1.))
                        })
                        .when_else(
                            vertical,
                            |s| s.w(px(7.)).right(px(1.)).h(length).top(position),
                            |s| s.h(px(7.)).bottom(px(1.)).w(length).left(position),
                        )
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            let pointer = if vertical {
                                event.position.y
                            } else {
                                event.position.x
                            };
                            press.update(cx, |state, _| *state = Some(pointer - position + px(1.)));
                            cx.stop_propagation();
                        }),
                )
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, w, _| {
                        if Metrics::read(&watch, vertical) != metrics {
                            w.on_next_frame(|w, _| w.refresh());
                        }
                        let sliding = drag.clone();
                        w.on_mouse_event(move |event: &MouseMoveEvent, phase, w, cx| {
                            if phase == DispatchPhase::Capture
                                && event.pressed_button == Some(MouseButton::Left)
                                && let Some(start) = *sliding.read(cx)
                            {
                                let pointer = if vertical {
                                    event.position.y
                                } else {
                                    event.position.x
                                };
                                let fraction = (pointer - start)
                                    / (metrics.length - px(2.) - length).max(px(1.));
                                scroll(&handle, vertical, metrics.max * fraction, w);
                            }
                        });
                        w.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && drag.read(cx).is_some()
                            {
                                drag.update(cx, |v, _| *v = None);
                            }
                        });
                    },
                )
                .absolute(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_reaches_end_even_with_a_minimum_length() {
        let mut metrics = Metrics {
            length: px(100.),
            max: px(900.),
            offset: px(900.),
        };
        assert_eq!(metrics.thumb(), (px(79.), px(20.)));
        metrics.offset = px(450.);
        assert_eq!(metrics.thumb(), (px(40.), px(20.)));
    }
}
