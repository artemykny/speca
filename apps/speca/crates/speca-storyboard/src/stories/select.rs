use super::input;
use crate::{Story, previews::Host};
use components::{Icon, Label, Select};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component, mock};

const STATUSES: [&str; 3] = ["Draft", "In review", "Completed"];

pub(super) const STORY: Story = component!(
    "Select",
    Icon::ChevronDown,
    "Choose a change status from a list.",
    { status: choice(&STATUSES, 0), small: false, disabled: false, pin_open: false },
    |host, window, cx| {
        let focus = input::focus(window, cx);
        let id = ("status", host.state::<()>(cx).entity_id());
        let label = Label::new("Status");
        let label = if disabled {
            label
        } else {
            label.for_control(&focus)
        };
        div()
            .w(px(224.))
            .flex()
            .flex_col()
            .gap_2()
            .child(label.render(host.theme()))
            .child(
                Select::new(id, STATUSES)
                    .selected(status)
                    .focus_handle(&focus)
                    .small(small)
                    .pinned(pin_open)
                    .disabled(disabled)
                    .on_select(mock!(cx, on_select => select(status)))
                    .render(host.theme(), window, cx)
                    .debug_selector(|| "status-select".into())
                    .aria_label("Status"),
            )
    },
);

#[cfg(test)]
mod tests;
