use std::{ops::RangeInclusive, rc::Rc};

pub use chrono::NaiveDate as CalendarDate;
use chrono::{Datelike, Days, Local, Months};
use gpui::{
    App, Div, ElementId, Entity, FontWeight, MouseButton, Role, Stateful, Window, div, prelude::*,
    px,
};

use super::Listener;
use crate::{Button, ButtonSize, ButtonVariant, Icon, Theme};

const CELL: f32 = 32.;
const RING: f32 = 3.;

pub struct Calendar {
    id: ElementId,
    month: CalendarDate,
    selection: Option<RangeInclusive<CalendarDate>>,
    allowed: RangeInclusive<CalendarDate>,
    outside: bool,
    on_month_change: Rc<Listener<CalendarDate>>,
    on_select: Rc<Listener<CalendarDate>>,
}

fn month_start(date: CalendarDate) -> CalendarDate {
    date.with_day(1).expect("every month has a first day")
}

fn grid(month: CalendarDate) -> Vec<Option<CalendarDate>> {
    let first = month_start(month);
    let offset = first.weekday().num_days_from_sunday() as usize;
    let count = first
        .checked_add_months(Months::new(1))
        .map_or(31, |next| (next - first).num_days() as usize);
    let cells = (count + offset).div_ceil(7) * 7;
    (0..cells)
        .map(|i| {
            if i < offset {
                first.checked_sub_days(Days::new((offset - i) as u64))
            } else {
                first.checked_add_days(Days::new((i - offset) as u64))
            }
        })
        .collect()
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>, month: CalendarDate) -> Self {
        Self {
            id: id.into(),
            month: month_start(month),
            selection: None,
            allowed: CalendarDate::MIN..=CalendarDate::MAX,
            outside: true,
            on_month_change: Rc::new(|_, _, _| {}),
            on_select: Rc::new(|_, _, _| {}),
        }
    }

    pub fn selected(mut self, date: Option<CalendarDate>) -> Self {
        self.selection = date.map(|value| value..=value);
        self
    }

    pub fn range(mut self, dates: RangeInclusive<CalendarDate>) -> Self {
        self.selection = Some(dates);
        self
    }

    pub fn allowed(mut self, dates: RangeInclusive<CalendarDate>) -> Self {
        self.allowed = dates;
        self
    }

    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.outside = show;
        self
    }

    pub fn on_month_change(
        mut self,
        handler: impl Fn(&CalendarDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Rc::new(handler);
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&CalendarDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Rc::new(handler);
        self
    }

    fn navigation(
        &self,
        forward: bool,
        theme: Theme,
        cursor: Entity<Option<(CalendarDate, CalendarDate)>>,
        grid_focused: bool,
    ) -> Stateful<Div> {
        let (label, icon, next) = if forward {
            (
                "Next month",
                Icon::ChevronRight,
                self.month.checked_add_months(Months::new(1)),
            )
        } else {
            (
                "Previous month",
                Icon::ChevronLeft,
                self.month.checked_sub_months(Months::new(1)),
            )
        };
        let change = self.on_month_change.clone();
        let enabled = next.is_some_and(|date| {
            (month_start(*self.allowed.start())..=month_start(*self.allowed.end())).contains(&date)
        });
        Button::new(label, label)
            .icon(icon)
            .size(ButtonSize::IconSmall)
            .variant(ButtonVariant::Ghost)
            .disabled(!enabled)
            .on_click(move |_, window, cx| {
                if let Some(date) = next {
                    cursor.update(cx, |state, _| *state = None);
                    change(&date, window, cx);
                }
            })
            .render(theme)
            .size(px(CELL))
            .when(grid_focused && enabled, |s| {
                // Keep the focus on the new month's selected day, today, or first available day.
                s.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            })
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let today = Local::now().date_naive();
        let month = self.month;
        let heading = month.format("%B %Y").to_string();
        let cells = grid(month);
        let cursor = window.use_keyed_state(self.id.clone(), cx, |_, _| {
            None::<(CalendarDate, CalendarDate)>
        });
        let focused = (*cursor.read(cx))
            .filter(|(displayed, date)| {
                *displayed == month && (self.outside || month_start(*date) == month)
            })
            .map(|(_, date)| date)
            .or_else(|| {
                self.selection
                    .as_ref()
                    .map(|range| *range.start())
                    .filter(|date| month_start(*date) == month)
            })
            .or_else(|| (month_start(today) == month).then_some(today))
            .filter(|date| self.allowed.contains(date))
            .or_else(|| {
                cells
                    .iter()
                    .flatten()
                    .copied()
                    .find(|date| month_start(*date) == month && self.allowed.contains(date))
            })
            .unwrap_or(month);
        let handle = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        });
        let handle = handle.read(cx).clone();
        let has_focus = handle.is_focused(window);
        let previous = self.navigation(false, theme, cursor.clone(), has_focus);
        let next = self.navigation(true, theme, cursor.clone(), has_focus);
        let mut table = div()
            .id("days")
            .role(Role::Grid)
            .aria_label(heading.clone())
            .track_focus(&handle)
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .text_color(theme.muted_foreground)
                    .text_size(px(12.8))
                    .line_height(px(19.2))
                    .h(px(20.))
                    .children(
                        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
                            .map(|weekday| div().w(px(CELL)).text_center().child(weekday)),
                    ),
            );
        for (row, week) in cells.chunks(7).enumerate() {
            let mut ring = None;
            let days = div()
                .id(("week", row))
                .role(Role::Row)
                .relative()
                .flex()
                .children(week.iter().enumerate().map(|(index, day)| {
                    let blank = || div().id(index).size(px(CELL));
                    let Some(date) = *day else {
                        return blank();
                    };
                    let outside = month_start(date) != month;
                    if outside && !self.outside {
                        return blank();
                    }
                    let allowed = self.allowed.contains(&date);
                    let selected = self.selection.as_ref().is_some_and(|r| r.contains(&date));
                    let range_start =
                        selected && self.selection.as_ref().is_some_and(|r| date == *r.start());
                    let range_end =
                        selected && self.selection.as_ref().is_some_and(|r| date == *r.end());
                    let inside = selected && !range_start && !range_end;
                    if has_focus && date == focused && allowed {
                        // Paint above adjacent dates without filling a transparent day button.
                        let radius = px(Theme::RADIUS_2XL + RING);
                        ring = Some(
                            div()
                                .debug_selector(|| "calendar-focus".into())
                                .absolute()
                                .top(px(-RING))
                                .left(px(index as f32 * CELL - RING))
                                .size(px(CELL + RING * 2.))
                                .border(px(RING))
                                .border_color(theme.ring.opacity(0.5))
                                .when(!inside || index == 0, |s| s.rounded_l(radius))
                                .when(!inside || index == 6, |s| s.rounded_r(radius)),
                        );
                    }
                    let choose = self.on_select.clone();
                    let target = cursor.clone();
                    let cell = div()
                        .id(date.num_days_from_ce())
                        .role(Role::GridCell)
                        .aria_label(date.format("%-d %B %Y").to_string())
                        .aria_selected(selected)
                        .flex()
                        .size(px(CELL))
                        .items_center()
                        .justify_center()
                        .line_height(px(14.))
                        .when(!inside, |s| s.rounded(px(Theme::RADIUS_2XL)))
                        .when(inside && index == 0, |s| s.rounded_l(px(Theme::RADIUS_2XL)))
                        .when(inside && index == 6, |s| s.rounded_r(px(Theme::RADIUS_2XL)))
                        .when((outside && !inside) || !allowed, |s| {
                            s.text_color(theme.muted_foreground)
                        })
                        .when(date == today || inside, |s| s.bg(theme.muted))
                        .when(selected && !inside, |s| {
                            s.bg(theme.primary).text_color(theme.primary_foreground)
                        })
                        .when(date == focused, |s| s.aria_active_descendant())
                        .child(date.day().to_string())
                        .when_else(
                            allowed,
                            |s| {
                                s.cursor_pointer()
                                    .when(!selected, |s| {
                                        s.hover(|s| s.bg(theme.muted).text_color(theme.foreground))
                                    })
                                    .when(theme.dark && selected, |s| {
                                        s.hover(|s| s.text_color(theme.foreground))
                                    })
                                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                        target.update(cx, |state, cx| {
                                            *state = Some((month, date));
                                            cx.notify();
                                        });
                                    })
                                    .on_click(move |_, window, cx| choose(&date, window, cx))
                            },
                            |s| s.opacity(0.5),
                        );
                    blank()
                        .relative()
                        .when(range_start != range_end, |s| {
                            s.child(div().absolute().h_full().w_4().bg(theme.muted).when_else(
                                range_start,
                                |s| s.right_0(),
                                |s| s.left_0(),
                            ))
                        })
                        .child(cell)
                }));
            table = table.child(days.children(ring));
        }

        table = table.on_key_down(move |event, window, cx| {
            let shift = event.keystroke.modifiers.shift;
            let weekday = u64::from(focused.weekday().num_days_from_sunday());
            let next = match event.keystroke.key.as_str() {
                "up" | "pageup" if shift => focused.checked_sub_months(Months::new(12)),
                "down" | "pagedown" if shift => focused.checked_add_months(Months::new(12)),
                "left" if shift => focused.checked_sub_months(Months::new(1)),
                "right" if shift => focused.checked_add_months(Months::new(1)),
                "home" => focused.checked_sub_days(Days::new(weekday)),
                "end" => focused.checked_add_days(Days::new(6 - weekday)),
                "up" => focused.checked_sub_days(Days::new(7)),
                "down" => focused.checked_add_days(Days::new(7)),
                "left" => focused.pred_opt(),
                "right" => focused.succ_opt(),
                "pageup" => focused.checked_sub_months(Months::new(1)),
                "pagedown" => focused.checked_add_months(Months::new(1)),
                "enter" | "space" if self.allowed.contains(&focused) => {
                    (self.on_select)(&focused, window, cx);
                    None
                }
                _ => return,
            };
            if let Some(date) = next.filter(|d| self.allowed.contains(d)) {
                if month_start(date) != month {
                    (self.on_month_change)(&month_start(date), window, cx);
                }
                cursor.update(cx, |target, cx| {
                    *target = Some((month_start(date), date));
                    cx.notify();
                });
            }
            cx.stop_propagation();
        });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap_4()
            .p_3()
            .bg(theme.background)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(previous)
                    .child(div().font_weight(FontWeight::MEDIUM).child(heading))
                    .child(next),
            )
            .child(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn month_grid_starts_on_sunday_and_includes_leap_day() {
        let date = CalendarDate::from_ymd_opt(2024, 2, 29).unwrap();
        let days = grid(date);
        assert_eq!(days.len(), 35);
        assert_eq!(days[0], CalendarDate::from_ymd_opt(2024, 1, 28));
        assert_eq!(days[32], Some(date));
        assert_eq!(days[34], CalendarDate::from_ymd_opt(2024, 3, 2));
    }
}
