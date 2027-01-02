use crate::Story;
use crate::previews::{sheet, tooltip};
use components::Icon;
use storyboard::Control;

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
