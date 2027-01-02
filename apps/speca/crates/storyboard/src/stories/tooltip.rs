use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{sheet, tooltip};

pub(super) const STORY: Story = Story::component(
    "Tooltip",
    Icon::Info,
    "A short hint positioned relative to its button.",
    tooltip::render,
)
.controls(&[
    Control::Toggle("Pin open", true),
    Control::Choice("Side", sheet::SIDES, 0),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
