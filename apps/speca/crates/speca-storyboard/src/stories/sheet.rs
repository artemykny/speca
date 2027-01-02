use crate::{Story, previews::Host};
use components::{Dialog, Icon, OverlaySide, Sheet};
use gpui::{div, prelude::*};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Sheet",
    Icon::PanelLeft,
    "Inspect a change in a panel along the window edge.",
    { side: OverlaySide::Right, close_button: true },
    |host, window, cx| {
        Sheet::new(details().show_close(close_button))
            .side(side)
            .render(host.theme(), window, cx)
    },
)
.passive();

pub(super) fn details() -> Dialog {
    Dialog::new("details", "Change details")
        .inline()
        .description("Review the files included in this draft.")
        .body(
            div()
                .flex()
                .flex_col()
                .px_4()
                .gap_1()
                .child("navigation.md")
                .child("search.md"),
        )
        .cancel("Close")
}
