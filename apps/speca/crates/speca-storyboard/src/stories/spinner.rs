use crate::{Story, previews::Host};
use components::{Button, Icon, Spinner, UiText};
use gpui::{Role, div, prelude::*};
use std::time::Duration;
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Spinner",
    Icon::Spinner,
    "Indicate that work is in progress.",
    {
        size: number(16, 8, 24),
        period_ms: number(1000, 100, 3000),
    },
    |host, _, _| {
        let t = host.theme();
        let spinner = || {
            Spinner::new()
                .size(size as f32)
                .period(Duration::from_millis(period_ms as u64))
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .ui_text()
            .gap_4()
            .child(
                div()
                    .id("loading")
                    .role(Role::Status)
                    .aria_label("Loading changes")
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(spinner().render(t))
                    .child("Loading changes…"),
            )
            .child(
                Button::new("saving", "Saving")
                    .disabled(true)
                    .render(t)
                    .flex_row_reverse()
                    .child(spinner().color(t.primary_foreground).render(t)),
            )
    },
)
.passive();
