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
            .round()
            .max(px(16.))
            .min(track);
        (
            px(1.) + (track - length) * (self.offset / self.max).clamp(0., 1.),
            length,
        )
    }

    fn scroll_for_thumb(self, position: Pixels) -> Pixels {
        let travel = self.length - px(2.) - self.thumb().1;
        if travel <= px(0.) {
            return self.offset;
        }
        self.max * ((position - px(1.)) / travel).clamp(0., 1.)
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
        self.render_with_viewport(div().id("viewport").size_full(), t, window, cx)
    }

    /// Use the caller's layout and scroll policy for the viewport.
    pub fn render_with_viewport(
        self,
        viewport: Stateful<Div>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let vertical = self.orientation == Orientation::Vertical;
        let handle = self.handle;
        let metrics = Metrics::read(&handle, vertical);
        let drag = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Pixels>);
        let press = drag.clone();
        let (position, length) = metrics.thumb();
        let keys = handle.clone();
        let track = handle.clone();
        let viewport = viewport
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
            .focus_visible(|s| {
                s.bg(t.background)
                    .border_color(t.ring.opacity(0.5))
                    .shadow(vec![t.focus_ring(0.5).spread_radius(px(2.))])
            })
            .on_key_down(move |e, w, cx| {
                let m = Metrics::read(&keys, vertical);
                let page = (m.length * 0.875).floor();
                let next = match e.keystroke.key.as_str() {
                    "home" => px(0.),
                    "end" => m.max,
                    "pageup" => m.offset - page,
                    "pagedown" => m.offset + page,
                    "up" if vertical => m.offset - px(40.),
                    "down" if vertical => m.offset + px(40.),
                    "left" if !vertical => m.offset - px(40.),
                    "right" if !vertical => m.offset + px(40.),
                    _ => return,
                };
                scroll(&keys, vertical, next, w);
                cx.stop_propagation();
            })
            .child(viewport)
            .when(metrics.max > px(0.), |s| {
                s.child(
                    div()
                        .id("track")
                        .role(Role::ScrollBar)
                        .debug_selector(|| "scrollbar".into())
                        .absolute()
                        .when_else(
                            vertical,
                            |s| s.w(px(10.)).right_0().top_0().h_full(),
                            |s| s.h(px(10.)).bottom_0().left_0().w_full(),
                        )
                        .when(self.auto_hide && drag.read(cx).is_none(), |s| {
                            s.opacity(0.).group_hover("scroll-area", |s| s.opacity(1.))
                        })
                        .child(div().absolute().bg(t.border).rounded_full().when_else(
                            vertical,
                            |s| s.w(px(7.)).right(px(1.)).h(length).top(position),
                            |s| s.h(px(7.)).bottom(px(1.)).w(length).left(position),
                        ))
                        .on_mouse_down(MouseButton::Left, move |event, w, cx| {
                            let (pointer, origin) = if vertical {
                                (event.position.y, track.bounds().top())
                            } else {
                                (event.position.x, track.bounds().left())
                            };
                            let local = pointer - origin;
                            // Keep the grab point on the thumb. A track press centers it first.
                            let grab = if (position..=position + length).contains(&local) {
                                local - position
                            } else {
                                // Base UI subtracts both 1px track insets on a jump.
                                let center = length * 0.5 + px(1.);
                                scroll(
                                    &track,
                                    vertical,
                                    metrics.scroll_for_thumb(local - center),
                                    w,
                                );
                                center
                            };
                            press.update(cx, |state, _| *state = Some(origin + grab));
                            w.prevent_default();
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
                                scroll(
                                    &handle,
                                    vertical,
                                    metrics.scroll_for_thumb(pointer - start),
                                    w,
                                );
                            }
                        });
                        w.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && drag.read(cx).is_some()
                            {
                                drag.update(cx, |v, cx| {
                                    *v = None;
                                    cx.notify();
                                });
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
        assert_eq!(metrics.thumb(), (px(83.), px(16.)));
        metrics.offset = px(450.);
        assert_eq!(metrics.thumb(), (px(42.), px(16.)));
        assert_eq!(metrics.scroll_for_thumb(px(42.)), px(450.));
        assert_eq!(metrics.scroll_for_thumb(px(101.)), px(900.));
    }
}
