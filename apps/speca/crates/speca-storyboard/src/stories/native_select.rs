use super::{input, radio_group::STATUSES};
use crate::{Story, previews::Host};
use components::{Icon, Label, NativeSelect, SelectOption};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component, mock};

pub(super) const STORY: Story = component!(
    "Native select",
    Icon::ChevronDown,
    "Organize related options under a group label.",
    { status: choice(&STATUSES, 0), small: false, disabled: false, pin_open: false },
    |host, window, cx| {
        let focus = input::focus(window, cx);
        let id = ("native-status", host.state::<()>(cx).entity_id());
        let options = [
            SelectOption::new(STATUSES[0]).group("In progress"),
            SelectOption::new(STATUSES[1]).group("In progress"),
            SelectOption::new(STATUSES[2]),
        ];
        div()
            .w(px(320.).min(window.viewport_size().width * 0.85))
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .child(
                Label::new("Change status")
                    .for_control(&focus)
                    .disabled(disabled)
                    .render(host.theme()),
            )
            .child(
                NativeSelect::new(id, options)
                    .selected(status)
                    .focus_handle(&focus)
                    .small(small)
                    .pinned(pin_open)
                    .disabled(disabled)
                    .on_select(mock!(cx, on_select => select(status)))
                    .render(host.theme(), window, cx)
                    .aria_label("Change status"),
            )
    },
);
