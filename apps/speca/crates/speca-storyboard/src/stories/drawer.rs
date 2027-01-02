use crate::Story;
use crate::previews::{drawer, sheet};
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Drawer",
    Icon::Layers,
    "An edge panel with an optional swipe handle and snap points.",
    drawer::render,
)
.passive()
.controls(&[
    Control::Choice("Side", sheet::SIDES, 2),
    Control::Toggle("Swipe handle", false),
    Control::Toggle("Modal", true),
    Control::Toggle("Snap points", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
