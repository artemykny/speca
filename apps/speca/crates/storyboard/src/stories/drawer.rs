use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::{drawer, sheet};

pub(super) const STORY: Story = Story::component(
    "Drawer",
    Icon::Layers,
    "Open a panel and drag its handle toward the edge to dismiss it.",
    drawer::render,
)
.controls(&[
    Control::Choice("Side", sheet::SIDES, 2),
    Control::Toggle("Swipe handle", false),
    Control::Toggle("Modal", true),
    Control::Toggle("Snap points", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
