use crate::{Story, previews::Host};
use components::{Button, ButtonVariant, Icon, OverlaySide, Placement, Tooltip};
use gpui::prelude::*;
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Tooltip",
    Icon::Info,
    "A short hint positioned relative to its button.",
    { pin_open: true, side: OverlaySide::Top },
    |host, window, cx| {
        let button = Button::new("save", "Save")
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|host, _, _, cx| {
                host.log("Clicked Save");
                cx.notify();
            }))
            .render(host.theme())
            .debug_selector(|| "tooltip-trigger".into());
        Tooltip::new("hint", button, "Save your changes")
            .pinned(pin_open)
            .placement(Placement::new(side))
            .render(host.theme(), window, cx)
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
