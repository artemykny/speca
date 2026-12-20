use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{popover, sheet};

pub(super) const STORY: Story = Story::component(
    "Popover",
    Icon::Pencil,
    "Edit a change name beside its trigger.",
    popover::render,
)
.controls(&[
    Control::Choice("Side", sheet::SIDES, 2),
    Control::Choice("Align", &["Start", "Center", "End"], 1),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
