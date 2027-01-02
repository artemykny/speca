use crate::{Story, previews::Host};
use components::{Calendar, CalendarDate, Icon, UiText};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Calendar",
    Icon::Grid,
    "Browse months and select or clear a date.",
    { show_outside_days: true },
    |host, window, cx| {
        let dates = host.state_with(cx, || Dates {
            month: CalendarDate::from_ymd_opt(2026, 11, 1).unwrap(),
            selected: CalendarDate::from_ymd_opt(2026, 11, 15),
        });
        let Dates { selected, month } = *dates.read(cx);
        let theme = host.theme();
        let months = dates.clone();
        let calendar = Calendar::new(("month", dates.entity_id()), month)
            .selected(selected)
            .show_outside_days(show_outside_days)
            .on_month_change(cx.listener(move |host, date: &CalendarDate, _, cx| {
                months.update(cx, |dates, _| dates.month = *date);
                host.log(date.format("%B %Y").to_string());
                cx.notify();
            }))
            .on_select(cx.listener(move |host, date: &CalendarDate, _, cx| {
                let next = (selected != Some(*date)).then_some(*date);
                dates.update(cx, |dates, _| dates.selected = next);
                host.log(
                    next.map_or_else(|| "Cleared date".to_owned(), |d| format!("Selected {d}")),
                );
                cx.notify();
            }))
            .render(theme, window, cx)
            .rounded(px(8.))
            .border_1()
            .border_color(theme.border);
        div().flex().flex_col().gap_2().child(calendar).child(
            div()
                .meta_text()
                .text_color(theme.muted_foreground)
                .child(selected.map_or_else(
                    || "Choose a date".to_owned(),
                    |date| date.format("%-d %B %Y").to_string(),
                )),
        )
    },
);

struct Dates {
    month: CalendarDate,
    selected: Option<CalendarDate>,
}
