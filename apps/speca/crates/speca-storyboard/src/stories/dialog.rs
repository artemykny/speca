use crate::Story;
use crate::previews::dialog;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Dialog",
    Icon::Plus,
    "A titled form with a close button and two footer actions.",
    dialog::render,
)
.passive()
.controls(&[
    Control::Toggle("Close button", true),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
