use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, BoxShadow, DispatchPhase, Div, ElementId, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Role, Stateful, Window, black, canvas, div, prelude::*, px,
    relative, white,
};

use super::Listener;
use crate::Theme;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SliderValue {
    pub start: f32,
    pub end: Option<f32>,
}

#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    step: f32,
    vertical: bool,
}

#[derive(Clone, Copy)]
struct Drag {
    upper: bool,
    origin: Point<Pixels>,
}

impl Scale {
    fn fraction(self, value: f32) -> f32 {
        ((value - self.min) / (self.max - self.min)).clamp(0., 1.)
    }

    fn pointer_value(self, point: Point<Pixels>, bounds: Bounds<Pixels>) -> f32 {
        let offset = if self.vertical {
            bounds.bottom() - point.y
        } else {
            point.x - bounds.left()
        };
        let length = if self.vertical {
            bounds.size.height
        } else {
            bounds.size.width
        };
        let fraction = ((offset - px(8.)) / (length - px(16.)).max(px(1.))).clamp(0., 1.);
        self.min + fraction * (self.max - self.min)
    }

    fn change(self, value: SliderValue, upper: bool, input: f32) -> SliderValue {
        let snapped = self.min + ((input - self.min) / self.step).round() * self.step;
        if upper {
            SliderValue {
                end: Some(snapped.clamp(value.start, self.max)),
                ..value
            }
        } else {
            SliderValue {
                start: snapped.clamp(self.min, value.end.unwrap_or(self.max)),
                ..value
            }
        }
    }
}

pub struct Slider {
    id: ElementId,
    value: SliderValue,
    scale: Scale,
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
            },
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
        let dragging = active
            .read(cx)
            .is_some_and(|drag| drag.origin != window.mouse_position());
        let track = div()
            .relative()
            .flex_1()
            .when_else(vertical, |s| s.w(px(4.)), |s| s.h(px(4.)))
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
            ));
        let mut frame = div()
            .id(self.id.clone())
            .role(Role::Group)
            .relative()
            .flex()
            .items_center()
            .rounded_full()
            .bg(theme.input.opacity(0.9))
            .when_else(
                vertical,
                |s| s.flex_col().min_h(px(160.)).h_full().w(px(4.)).py_2(),
                |s| s.w_full().h(px(4.)).px_2(),
            )
            .when(self.disabled, |s| s.opacity(0.5))
            .child(
                track.children([Some(start), value.end].into_iter().enumerate().filter_map(
                    |(index, number)| {
                        let number = number?;
                        let upper = index == 1;
                        let offset = relative(scale.fraction(number));
                        Some(
                            div()
                                .id(index)
                                .group("slider-thumb")
                                .role(Role::Slider)
                                .aria_numeric_value(number.into())
                                .aria_numeric_value_step(scale.step.into())
                                .aria_min_numeric_value(
                                    if upper { start } else { scale.min }.into(),
                                )
                                .aria_max_numeric_value(
                                    if upper {
                                        scale.max
                                    } else {
                                        value.end.unwrap_or(scale.max)
                                    }
                                    .into(),
                                )
                                .absolute()
                                .size(px(16.))
                                .rounded_full()
                                .shadow(vec![
                                    BoxShadow::new(px(0.), px(0.), black().opacity(0.1))
                                        .spread_radius(px(1.)),
                                ])
                                .when(!self.disabled && !dragging, |s| {
                                    s.hover(|s| s.shadow(Vec::new())).child(
                                        div()
                                            .absolute()
                                            .inset(px(-4.))
                                            .rounded_full()
                                            .border(px(4.))
                                            .border_color(theme.ring.opacity(0.3))
                                            .opacity(0.)
                                            .group_hover("slider-thumb", |s| s.opacity(1.)),
                                    )
                                })
                                .child(div().size_full().rounded_full().bg(white()).shadow_md())
                                .when_else(
                                    vertical,
                                    |s| s.bottom(offset).mb(px(-8.)).left(px(-6.)),
                                    |s| s.left(offset).ml(px(-8.)).top(px(-6.)),
                                )
                                .when(!self.disabled, |s| {
                                    s.tab_index(0).cursor_pointer().when_some(
                                        self.on_change.clone(),
                                        |s, handler| {
                                            s.on_key_down(move |event, window, cx| {
                                                let next = match event.keystroke.key.as_str() {
                                                    "up" | "right" => number + scale.step,
                                                    "down" | "left" => number - scale.step,
                                                    "home" => scale.min,
                                                    "end" => scale.max,
                                                    _ => return,
                                                };
                                                handler(
                                                    &scale.change(value, upper, next),
                                                    window,
                                                    cx,
                                                );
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
            let bounds = Rc::new(Cell::new(Bounds::default()));
            let press = active.clone();
            let rect = bounds.clone();
            let drag = change.clone();
            frame = frame
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    let number = scale.pointer_value(event.position, rect.get());
                    let upper = value
                        .end
                        .is_some_and(|end| (end - number).abs() < (start - number).abs());
                    press.update(cx, |state, _| {
                        *state = Some(Drag {
                            upper,
                            origin: event.position,
                        });
                    });
                    change(&scale.change(value, upper, number), window, cx);
                })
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
                                        let number = scale.pointer_value(event.position, area);
                                        drag(
                                            &scale.change(value, active.upper, number),
                                            window,
                                            cx,
                                        );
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
    fn snaps_relative_to_minimum_and_keeps_thumbs_ordered() {
        let scale = Scale {
            min: 5.,
            max: 95.,
            step: 10.,
            vertical: false,
        };
        let range = SliderValue {
            start: 25.,
            end: Some(55.),
        };
        assert_eq!(scale.change(range, false, 32.).start, 35.);
        assert_eq!(scale.change(range, false, 90.).start, 55.);
        assert_eq!(scale.change(range, true, 0.).end, Some(25.));
    }

    #[test]
    fn maps_thumb_centers_to_the_full_track_range() {
        let scale = Scale {
            min: 50.,
            max: 150.,
            step: 10.,
            vertical: false,
        };
        let bounds = Bounds::new(point(px(10.), px(0.)), gpui::size(px(384.), px(4.)));
        for (x, expected) in [(18., 50.), (202., 100.), (386., 150.)] {
            assert_eq!(scale.pointer_value(point(px(x), px(2.)), bounds), expected);
        }
    }
}
