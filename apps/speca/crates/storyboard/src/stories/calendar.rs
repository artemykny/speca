use crate::{Gallery, catalog::Story};
use components::{Calendar, CalendarDate, Icon, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Calendar",
    Icon::Grid,
    "Browse months and select or clear a date.",
    render,
);

struct Dates {
    month: CalendarDate,
    selected: Option<CalendarDate>,
}

impl Default for Dates {
    fn default() -> Self {
        Self {
            month: CalendarDate::from_ymd_opt(2026, 11, 1).unwrap(),
            selected: CalendarDate::from_ymd_opt(2026, 11, 15),
        }
    }
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let dates = gallery.story.state::<Dates>(cx);
    let selected = dates.read(cx).selected;
    let month = dates.read(cx).month;
    let theme = gallery.theme;
    let calendar = Calendar::new(("month", dates.entity_id()), month)
        .selected(selected)
        .on_month_change(cx.listener(|gallery, date: &CalendarDate, _, cx| {
            gallery
                .story
                .state::<Dates>(cx)
                .update(cx, |dates, _| dates.month = *date);
            gallery.story.log(date.format("%B %Y").to_string());
            cx.notify();
        }))
        .on_select(cx.listener(move |gallery, date: &CalendarDate, _, cx| {
            let next = (selected != Some(*date)).then_some(*date);
            gallery
                .story
                .state::<Dates>(cx)
                .update(cx, |dates, _| dates.selected = next);
            gallery
                .story
                .log(next.map_or_else(|| "Cleared date".to_owned(), |d| format!("Selected {d}")));
            cx.notify();
        }))
        .render(theme, window, cx)
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border);
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(calendar)
        .child(
            div()
                .meta_text()
                .text_color(theme.muted_foreground)
                .child(selected.map_or_else(
                    || "Choose a date".to_owned(),
                    |date| date.format("%-d %B %Y").to_string(),
                )),
        )
        .into_any_element()
}
