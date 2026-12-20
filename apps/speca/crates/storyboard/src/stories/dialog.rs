use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::dialog;

pub(super) const STORY: Story = Story::component(
    "Dialog",
    Icon::Plus,
    "Name a change and submit it with Enter.",
    dialog::render,
)
.controls(&[
    Control::Toggle("Close button", true),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
