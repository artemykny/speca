use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{popover, sheet};

pub(super) const STORY: Story = Story::component(
    "Popover",
    Icon::Pencil,
    "A form positioned relative to its trigger.",
    popover::render,
)
.controls(&[
    Control::Toggle("Pin open", true),
    Control::Choice("Side", sheet::SIDES, 2),
    Control::Choice("Align", &["Start", "Center", "End"], 1),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
