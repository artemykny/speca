use crate::Theme;
use gpui::{
    App, Bounds, Context, Div, ElementId, FocusHandle, FontWeight, Hsla, Pixels, Role,
    SharedString, Stateful, Window, canvas, div, prelude::*, px, relative,
};
use std::cell::Cell;

pub struct ChartSeries {
    label: SharedString,
    values: Vec<f32>,
    color: Option<Hsla>,
}

impl ChartSeries {
    pub fn new(label: impl Into<SharedString>, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            label: label.into(),
            values: values.into_iter().collect(),
            color: None,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

pub struct Chart {
    id: ElementId,
    labels: Vec<SharedString>,
    series: Vec<ChartSeries>,
    legend: bool,
}

struct Readout {
    label: SharedString,
    // Keep a slot for every series so a missing value cannot move its neighbours.
    entries: Vec<Option<(SharedString, Hsla, f32)>>,
    theme: Theme,
}

fn swatch(color: Hsla, size: f32) -> Div {
    div().size(px(size)).rounded(px(2.)).bg(color)
}

impl Readout {
    fn render(&self, x: Pixels, y: Pixels, bounds: Bounds<Pixels>) -> Div {
        let t = self.theme;
        let width = px(128.).min(bounds.size.width);
        let entries = self.entries.iter().flatten();
        let height = px(28. + 18. * entries.clone().count() as f32);
        let position = |cursor: Pixels, length: Pixels, limit: Pixels| {
            let gap = px(10.);
            if cursor + gap + length <= limit {
                cursor + gap
            } else {
                (cursor - gap - length).max(px(0.))
            }
        };
        div()
            .absolute()
            .debug_selector(|| "chart-readout".into())
            .min_w(width)
            .max_w_full()
            .left(position(x, width, bounds.size.width))
            .top(position(y, height, bounds.size.height))
            .rounded(px(Theme::RADIUS_XL))
            .shadow(t.popup_shadows())
            .px(px(10.))
            .py(px(6.))
            .bg(t.popover)
            .text_color(t.foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.label.clone()),
            )
            .children(entries.map(|(name, color, value)| {
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .line_height(px(12.))
                    .child(swatch(*color, 10.))
                    .child(
                        div()
                            .flex_1()
                            .text_color(t.muted_foreground)
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .font_family(if cfg!(target_os = "macos") {
                                "Menlo"
                            } else {
                                "monospace"
                            })
                            .font_weight(FontWeight::MEDIUM)
                            .child(value.to_string()),
                    )
            }))
    }
}

fn extent(series: &[ChartSeries], count: usize) -> (f32, f32) {
    let (min, max) = series
        .iter()
        .flat_map(|s| s.values.iter().take(count))
        .filter(|n| n.is_finite())
        .fold((0_f32, 0_f32), |(low, high), &v| (low.min(v), high.max(v)));
    if min == max { (0., 1.) } else { (min, max) }
}

// Recharts fits five evenly spaced ticks around zero, extending the domain
// to the next readable tick instead of stretching the tallest bar to the top.
fn tick_domain((low, high): (f32, f32)) -> (f32, f32) {
    let rough = (high - low) / 4.;
    if !rough.is_finite() || rough <= 0. {
        return (low, high);
    }
    let order = rough.log10().floor();
    let increment = if order == 0. {
        1.
    } else {
        0.5 * 10_f32.powf(order)
    };
    if increment == 0. {
        return (low, high);
    }
    let mut step = (rough / increment).ceil() * increment;
    while (high / step).ceil() + (-low / step).ceil() > 4. {
        step += increment;
    }
    let start = if high == 0. {
        -4. * step
    } else {
        (low / step).floor() * step
    };
    (start, start + 4. * step)
}

impl Chart {
    pub fn new(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            labels: labels.into_iter().map(Into::into).collect(),
            series: vec![],
            legend: false,
        }
    }

    pub fn series(mut self, series: ChartSeries) -> Self {
        self.series.push(series);
        self
    }

    pub fn legend(mut self, visible: bool) -> Self {
        self.legend = visible;
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let (min, max) = tick_domain(extent(&self.series, self.labels.len()));
        let span = max - min;
        let baseline = -min / span;
        let color = |index: usize| {
            self.series[index]
                .color
                .unwrap_or(t.chart[index % t.chart.len()])
        };
        let columns = self
            .labels
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let entries = self
                    .series
                    .iter()
                    .enumerate()
                    .map(|(j, series)| {
                        let value = *series.values.get(i)?;
                        value
                            .is_finite()
                            .then(|| (series.label.clone(), color(j), value))
                    })
                    .collect();
                Readout {
                    label: label.clone(),
                    entries,
                    theme: t,
                }
            })
            .collect();
        let plot = Plot {
            columns,
            baseline,
            span,
            theme: t,
        };
        div()
            .id(self.id)
            .role(Role::Figure)
            .flex()
            .flex_col()
            .p(px(5.))
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(t.muted_foreground)
            .child(plot)
            .child(div().flex().flex_none().h(px(30.)).pt(px(4.)).children(
                self.labels.into_iter().map(|label| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_center()
                        .truncate()
                        .child(label)
                }),
            ))
            .when(self.legend, |s| {
                s.child(
                    div()
                        .flex()
                        .justify_center()
                        .pt_3()
                        .gap_4()
                        .text_color(t.foreground)
                        .children(self.series.iter().enumerate().map(|(i, series)| {
                            div()
                                .flex()
                                .gap(px(6.))
                                .items_center()
                                .child(swatch(color(i), 8.))
                                .child(series.label.clone())
                        })),
                )
            })
    }
}

struct Cursor {
    focus: FocusHandle,
    bounds: Cell<Bounds<Pixels>>,
    active: Option<usize>,
    pointer_y: Option<Pixels>,
}

impl Cursor {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_index(0).tab_stop(true);
        cx.on_blur(&focus, window, |cursor, _, cx| {
            cursor.select(Some(0), None, cx)
        })
        .detach();
        Self {
            focus,
            bounds: Cell::default(),
            active: Some(0),
            pointer_y: None,
        }
    }

    fn select(&mut self, active: Option<usize>, pointer_y: Option<Pixels>, cx: &mut Context<Self>) {
        if self.active != active || self.pointer_y != pointer_y {
            self.active = active;
            self.pointer_y = pointer_y;
            cx.notify();
        }
    }
}

#[derive(IntoElement)]
struct Plot {
    columns: Vec<Readout>,
    baseline: f32,
    span: f32,
    theme: Theme,
}

impl RenderOnce for Plot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = self.theme;
        let count = self.columns.len();
        let cursor = window.use_state(cx, Cursor::new);
        let state = cursor.read(cx);
        let bounds = state.bounds.get();
        let keyboard_focus = state.focus.is_focused(window) && window.last_input_was_keyboard();
        let active = state
            .active
            .filter(|i| *i < count && (keyboard_focus || state.pointer_y.is_some()));
        let (measure, hover, keyboard) = (cursor.clone(), cursor.clone(), cursor.clone());
        div()
            .id("plot")
            .debug_selector(|| "chart-plot".into())
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .w_full()
            .when(count > 0, |s| {
                s.track_focus(&state.focus)
                    .on_key_down(move |event, _, cx| {
                        let index = active.unwrap_or(0);
                        let next = match event.keystroke.key.as_str() {
                            "left" => Some(index.saturating_sub(1)),
                            "right" => Some((index + 1).min(count - 1)),
                            "escape" if active.is_some() => None,
                            _ => return,
                        };
                        keyboard.update(cx, |state, cx| state.select(next, None, cx));
                        cx.stop_propagation();
                    })
                    .on_hover(move |over, _, cx| {
                        if !over && hover.read(cx).pointer_y.is_some() {
                            hover.update(cx, |state, cx| state.select(Some(0), None, cx));
                        }
                    })
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, _, cx| {
                        measure.read(cx).bounds.set(bounds);
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children((0..=4).map(|i| {
                div()
                    .absolute()
                    .bottom(relative(i as f32 / 4.))
                    .mb(px(-0.5))
                    .h_px()
                    .w_full()
                    .bg(t.border.opacity(0.5))
            }))
            .children(self.columns.iter().enumerate().map(|(i, column)| {
                let cursor = cursor.clone();
                let details = column
                    .entries
                    .iter()
                    .flatten()
                    .map(|(name, _, v)| format!("{name} {v}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let label = if details.is_empty() {
                    column.label.clone()
                } else {
                    format!("{}, {details}", column.label).into()
                };
                div()
                    .id(i)
                    .role(Role::Group)
                    .aria_label(label)
                    .flex()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .px(relative(0.1 / count as f32))
                    .when(active == Some(i), |s| {
                        s.bg(t.muted).aria_active_descendant()
                    })
                    .on_mouse_move(move |event, _, cx| {
                        cursor.update(cx, |state, cx| {
                            let y = event.position.y - state.bounds.get().top();
                            state.select(Some(i), Some(y), cx);
                        });
                    })
                    .children(column.entries.iter().enumerate().map(|(j, entry)| {
                        div().relative().flex_1().h_full().when_some(
                            entry.as_ref(),
                            |s, (_, color, v)| {
                                s.child(
                                    div()
                                        .debug_selector(move || format!("chart-bar-{i}-{j}"))
                                        .absolute()
                                        .w_full()
                                        .bottom(relative(self.baseline + v.min(0.) / self.span))
                                        .h(relative(v.abs() / self.span))
                                        .bg(*color)
                                        .rounded(px(4.)),
                                )
                            },
                        )
                    }))
            }))
            .when_some(
                active.filter(|&i| self.columns[i].entries.iter().any(Option::is_some)),
                |s, i| {
                    let x = bounds.size.width * ((i as f32 + 0.5) / count as f32);
                    // Keyboard navigation uses the chart midpoint including the tick labels.
                    let y = state
                        .pointer_y
                        .unwrap_or((bounds.size.height + px(30.)) * 0.5 + px(3.));
                    s.child(self.columns[i].render(x, y, bounds))
                },
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_scale_uses_the_reference_chart_ticks() {
        assert_eq!(tick_domain((0., 15.)), (0., 16.));
        assert_eq!(tick_domain((-3., 7.)), (-3., 9.));
        assert_eq!(tick_domain((-15., 0.)), (-16., 0.));
    }

    #[test]
    fn scale_includes_zero_and_only_visible_finite_values() {
        assert_eq!(extent(&[], 0), (0., 1.));
        assert_eq!(
            extent(&[ChartSeries::new("one", [0., f32::NAN])], 2),
            (0., 1.)
        );
        let sets = [
            ChartSeries::new("one", [-3., 2., 99.]),
            ChartSeries::new("two", [1., 7.]),
        ];
        assert_eq!(extent(&sets, 2), (-3., 7.));
    }
}
