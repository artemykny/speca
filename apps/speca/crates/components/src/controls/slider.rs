use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, BoxShadow, DispatchPhase, Div, ElementId, FocusHandle, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Role, SharedString, Stateful,
    Window, black, canvas, div, linear_color_stop, linear_gradient, prelude::*, px, relative,
    white,
};

use super::Listener;
use crate::Theme;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SliderValue {
    pub start: f32,
    pub end: Option<f32>,
}

impl SliderValue {
    fn move_thumb(self, upper: bool, next: f32) -> Self {
        if upper {
            Self {
                start: self.start.min(next),
                end: Some(next),
            }
        } else {
            Self {
                start: next,
                end: self.end.map(|end| end.max(next)),
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    step: f32,
    vertical: bool,
    thumb_radius: Pixels,
}

#[derive(Clone, Copy)]
struct Drag {
    upper: bool,
    thumb_press: Option<Point<Pixels>>,
    offset: Pixels,
}

impl Scale {
    fn fraction(self, value: f32) -> f32 {
        ((value - self.min) / (self.max - self.min)).clamp(0., 1.)
    }

    // Measure both axes from the centre of the thumb at the minimum value.
    fn position(self, point: Point<Pixels>, bounds: Bounds<Pixels>) -> (Pixels, Pixels) {
        let (offset, length) = if self.vertical {
            (bounds.bottom() - point.y, bounds.size.height)
        } else {
            (point.x - bounds.left(), bounds.size.width)
        };
        (
            offset - self.thumb_radius,
            (length - self.thumb_radius * 2.).max(px(1.)),
        )
    }

    fn press(self, value: SliderValue, point: Point<Pixels>, bounds: Bounds<Pixels>) -> Drag {
        let (position, length) = self.position(point, bounds);
        let distance = |number| position - length * self.fraction(number);
        let mut upper = false;
        let mut offset = distance(value.start);
        if let Some(end) = value.end {
            let other = distance(end);
            // The upper thumb paints last and wins track ties. Grab the lower
            // thumb when both are at the maximum so the range can reopen.
            if (other.abs() <= self.thumb_radius && value.start < self.max)
                || (other.abs() > self.thumb_radius && other.abs() <= offset.abs())
            {
                upper = true;
                offset = other;
            }
        }
        let over_thumb = offset.abs() <= self.thumb_radius;
        Drag {
            upper,
            thumb_press: over_thumb.then_some(point),
            offset: if over_thumb { offset } else { px(0.) },
        }
    }

    fn snap(self, input: f32) -> f32 {
        self.min + ((input - self.min) / self.step).round() * self.step
    }

    fn pointer_value(self, point: Point<Pixels>, bounds: Bounds<Pixels>, offset: Pixels) -> f32 {
        let (position, length) = self.position(point, bounds);
        let fraction = ((position - offset) / length).clamp(0., 1.);
        self.snap(self.min + fraction * (self.max - self.min))
            .clamp(self.min, self.max)
    }
}

pub struct Slider {
    id: ElementId,
    value: SliderValue,
    scale: Scale,
    effort: Option<SharedString>,
    focus: Option<FocusHandle>,
    disabled: bool,
    on_change: Option<Rc<Listener<SliderValue>>>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: SliderValue {
                start: value,
                end: None,
            },
            scale: Scale {
                min: 0.,
                max: 100.,
                step: 1.,
                vertical: false,
                thumb_radius: px(8.),
            },
            effort: None,
            focus: None,
            disabled: false,
            on_change: None,
        }
    }

    pub fn limits(mut self, min: f32, max: f32) -> Self {
        assert!(min < max);
        self.scale.min = min;
        self.scale.max = max;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        assert!(step > 0.);
        self.scale.step = step;
        self
    }

    pub fn upper_thumb(mut self, value: f32) -> Self {
        self.value.end = Some(value);
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.scale.vertical = vertical;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(super) fn effort_style(mut self, label: impl Into<SharedString>) -> Self {
        self.scale.thumb_radius = px(14.);
        self.effort = Some(label.into());
        self
    }

    pub fn focus_handle(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let scale = self.scale;
        let vertical = scale.vertical;
        let effort = self.effort.is_some();
        let radius = scale.thumb_radius;
        let thickness = px(if effort { 24. } else { 4. });
        let start = self.value.start.clamp(scale.min, scale.max);
        let value = SliderValue {
            start,
            end: self.value.end.map(|n| n.clamp(start, scale.max)),
        };
        let low = if value.end.is_some() {
            scale.fraction(start)
        } else {
            0.
        };
        let high = scale.fraction(value.end.unwrap_or(start));
        let active = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Drag>);
        let handles = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            [(); 2].map(|_| cx.focus_handle().tab_index(0).tab_stop(true))
        });
        let mut handles = handles.read(cx).clone();
        if let Some(focus) = self.focus {
            handles[0] = focus;
        }
        let dragging = active
            .read(cx)
            .is_some_and(|drag| drag.thumb_press != Some(window.mouse_position()));
        let bounds = Rc::new(Cell::new(Bounds::default()));
        // The thumbs extend outside the track, so both need the press handler.
        let press = {
            let rect = bounds.clone();
            let active = active.clone();
            let handles = handles.clone();
            let change = self.on_change.clone();
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                let bounds = rect.get();
                let grab = scale.press(value, event.position, bounds);
                window.focus(&handles[usize::from(grab.upper)], cx);
                window.prevent_default();
                cx.stop_propagation();
                active.update(cx, |state, _| *state = Some(grab));
                if grab.thumb_press.is_none()
                    && let Some(change) = &change
                {
                    let number = scale.pointer_value(event.position, bounds, grab.offset);
                    let next = value.move_thumb(grab.upper, number);
                    if next != value {
                        change(&next, window, cx);
                    }
                }
            }
        };
        let track = div().relative().flex_1();
        let track = if effort {
            // Extend the same gradient to the outer edge so the rounded end
            // stays continuous as the thumb moves between its inset centres.
            track.h(thickness).child(
                div()
                    .absolute()
                    .left(-radius)
                    .right(relative(1. - high))
                    .h_full()
                    .rounded_l_full()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(theme.foreground, 0.),
                        linear_color_stop(theme.muted_foreground, 1.),
                    )),
            )
        } else {
            track
                .when_else(vertical, |s| s.w(thickness), |s| s.h(thickness))
                // Thumb centres travel between the two 8px insets. The single-value
                // fill also covers the track from its outer edge to the first centre.
                .when(value.end.is_none(), |s| {
                    s.child(div().absolute().bg(theme.primary).when_else(
                        vertical,
                        |s| s.bottom(px(-8.)).h_2().w_full().rounded_b_full(),
                        |s| s.left(px(-8.)).w_2().h_full().rounded_l_full(),
                    ))
                })
                .child(div().absolute().bg(theme.primary).when_else(
                    vertical,
                    |s| s.w_full().bottom(relative(low)).h(relative(high - low)),
                    |s| s.h_full().left(relative(low)).w(relative(high - low)),
                ))
        };
        let mut frame = div()
            .id(self.id.clone())
            .role(Role::Group)
            .relative()
            .flex()
            .items_center()
            .rounded_full()
            .bg(if effort {
                theme.border
            } else {
                theme.input.opacity(0.9)
            })
            .when_else(
                vertical,
                |s| {
                    s.flex_col()
                        .min_h(px(160.))
                        .h_full()
                        .w(thickness)
                        .py(radius)
                },
                |s| s.w_full().h(thickness).px(radius),
            )
            .when(self.disabled, |s| s.opacity(0.5))
            .child(
                track.children([Some(start), value.end].into_iter().enumerate().filter_map(
                    |(index, number)| {
                        let number = number?;
                        let upper = index == 1;
                        // Keyboard adjustments stop at the neighbouring thumb.
                        // Pointer drags can push it along the track.
                        let (min, max) = if upper {
                            (start, scale.max)
                        } else {
                            (scale.min, value.end.unwrap_or(scale.max))
                        };
                        let offset = relative(scale.fraction(number));
                        Some(
                            div()
                                .id(index)
                                .group("slider-thumb")
                                .role(Role::Slider)
                                .aria_numeric_value(number.into())
                                .aria_numeric_value_step(scale.step.into())
                                .aria_min_numeric_value(min.into())
                                .aria_max_numeric_value(max.into())
                                .when_some(self.effort.clone(), |s, label| {
                                    s.aria_label("Reasoning effort")
                                        .aria_value(label)
                                        .debug_selector(|| "effort-thumb".into())
                                })
                                .absolute()
                                .size(radius * 2.)
                                .rounded_full()
                                .shadow(vec![
                                    BoxShadow::new(px(0.), px(0.), black().opacity(0.1))
                                        .spread_radius(px(1.)),
                                ])
                                .when(effort && !self.disabled, |s| {
                                    s.focus_visible(|s| {
                                        s.shadow(vec![
                                            BoxShadow::new(
                                                px(0.),
                                                px(0.),
                                                theme.foreground.opacity(0.5),
                                            )
                                            .spread_radius(px(2.)),
                                        ])
                                    })
                                })
                                .when(!effort && !self.disabled && !dragging, |s| {
                                    let focused = handles[index].is_focused(window)
                                        && window.last_input_was_keyboard();
                                    s.focus_visible(|s| s.shadow(Vec::new()))
                                        .hover(|s| s.shadow(Vec::new()))
                                        .child(
                                            div()
                                                .absolute()
                                                .inset(px(-4.))
                                                .rounded_full()
                                                .border(px(4.))
                                                .border_color(theme.ring.opacity(0.3))
                                                .when(!focused, |s| s.opacity(0.))
                                                .group_hover("slider-thumb", |s| s.opacity(1.)),
                                        )
                                })
                                .child(div().size_full().rounded_full().bg(white()).shadow(vec![
                                    BoxShadow::new(px(0.), px(4.), black().opacity(0.1))
                                        .blur_radius(px(3.))
                                        .spread_radius(px(-1.)),
                                    BoxShadow::new(px(0.), px(2.), black().opacity(0.1))
                                        .blur_radius(px(2.))
                                        .spread_radius(px(-2.)),
                                ]))
                                .when_else(
                                    vertical,
                                    |s| s.bottom(offset).mb(-radius).left(thickness * 0.5 - radius),
                                    |s| s.left(offset).ml(-radius).top(thickness * 0.5 - radius),
                                )
                                .when(!self.disabled, |s| {
                                    s.track_focus(&handles[index]).cursor_pointer().when_some(
                                        self.on_change.clone(),
                                        |s, handler| {
                                            s.on_mouse_down(MouseButton::Left, press.clone())
                                                .on_key_down(move |event, window, cx| {
                                                    let step = if event.keystroke.modifiers.shift {
                                                        10.
                                                    } else {
                                                        scale.step
                                                    };
                                                    let number = scale.snap(number);
                                                    let next = match event.keystroke.key.as_str() {
                                                        "up" | "right" => number + step,
                                                        "down" | "left" => number - step,
                                                        "pageup" => number + 10.,
                                                        "pagedown" => number - 10.,
                                                        "home" => min,
                                                        "end" => max,
                                                        _ => return,
                                                    };
                                                    let next = value
                                                        .move_thumb(upper, next.clamp(min, max));
                                                    if next != value {
                                                        handler(&next, window, cx);
                                                    }
                                                    cx.stop_propagation();
                                                })
                                        },
                                    )
                                }),
                        )
                    },
                )),
            );
        if let Some(change) = self.on_change
            && !self.disabled
        {
            frame = frame
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, press)
                .child(
                    canvas(
                        |_, _, _| (),
                        move |area, _, window, _| {
                            bounds.set(area);
                            let moving = active.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    if phase == DispatchPhase::Capture
                                        && event.pressed_button == Some(MouseButton::Left)
                                        && let Some(active) = *moving.read(cx)
                                    {
                                        let number = scale.pointer_value(
                                            event.position,
                                            area,
                                            active.offset,
                                        );
                                        let next = value.move_thumb(active.upper, number);
                                        if next != value {
                                            change(&next, window, cx);
                                        }
                                    }
                                },
                            );
                            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                                if phase == DispatchPhase::Capture
                                    && event.button == MouseButton::Left
                                {
                                    active.update(cx, |state, cx| {
                                        if state.take().is_some() {
                                            cx.notify();
                                        }
                                    });
                                }
                            });
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                );
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;
    #[test]
    fn snaps_relative_to_minimum_and_pushes_the_other_thumb() {
        let scale = Scale {
            min: 5.,
            max: 95.,
            step: 10.,
            vertical: false,
            thumb_radius: px(8.),
        };
        let range = SliderValue {
            start: 25.,
            end: Some(55.),
        };
        assert_eq!(scale.snap(32.), 35.);
        assert_eq!(
            range.move_thumb(false, 85.),
            SliderValue {
                start: 85.,
                end: Some(85.)
            }
        );
        assert_eq!(
            range.move_thumb(true, 5.),
            SliderValue {
                start: 5.,
                end: Some(5.)
            }
        );
    }

    #[test]
    fn maps_thumb_centers_to_the_full_track_range() {
        let scale = Scale {
            min: 50.,
            max: 150.,
            step: 10.,
            vertical: false,
            thumb_radius: px(8.),
        };
        let bounds = Bounds::new(point(px(10.), px(0.)), gpui::size(px(384.), px(4.)));
        for (x, expected) in [(18., 50.), (202., 100.), (386., 150.)] {
            assert_eq!(
                scale.pointer_value(point(px(x), px(2.)), bounds, px(0.)),
                expected
            );
        }
    }

    #[test]
    fn effort_thumb_uses_inset_stops_and_keeps_its_drag_offset() {
        let slider = Slider::new("effort", 1.)
            .limits(0., 3.)
            .effort_style("Medium");
        let scale = slider.scale;
        let bounds = Bounds::new(point(px(0.), px(0.)), gpui::size(px(232.), px(24.)));
        let at = |x| point(px(x), px(12.));
        for (x, expected) in [
            (0., 0.),
            (14., 0.),
            (82., 1.),
            (150., 2.),
            (218., 3.),
            (232., 3.),
        ] {
            assert_eq!(scale.pointer_value(at(x), bounds, px(0.)), expected);
        }
        let drag = scale.press(slider.value, at(95.), bounds);
        assert_eq!(drag.thumb_press, Some(at(95.)));
        assert_eq!(scale.pointer_value(at(128.), bounds, drag.offset), 1.);
        assert_eq!(scale.pointer_value(at(130.), bounds, drag.offset), 2.);
    }

    #[test]
    fn off_center_drag_preserves_the_grab_offset_on_both_axes() {
        let value = SliderValue {
            start: 50.,
            end: None,
        };
        for vertical in [false, true] {
            let scale = Scale {
                min: 0.,
                max: 100.,
                step: 1.,
                vertical,
                thumb_radius: px(8.),
            };
            let bounds = Bounds::new(point(px(0.), px(0.)), gpui::size(px(116.), px(116.)));
            let at = |n| {
                if vertical {
                    point(px(58.), px(116. - n))
                } else {
                    point(px(n), px(58.))
                }
            };
            let grab = scale.press(value, at(64.), bounds);
            assert_eq!(grab.thumb_press, Some(at(64.)));
            assert_eq!(scale.pointer_value(at(74.), bounds, grab.offset), 60.);
        }
    }
}
