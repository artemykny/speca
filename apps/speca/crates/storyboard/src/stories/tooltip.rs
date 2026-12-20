use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{sheet, tooltip};

pub(super) const STORY: Story = Story::component(
    "Tooltip",
    Icon::Info,
    "Hover over the button or focus it to see the hint.",
    tooltip::render,
)
.controls(&[Control::Choice("Side", sheet::SIDES, 0)]);

#[cfg(all(test, debug_assertions))]
mod tests;
