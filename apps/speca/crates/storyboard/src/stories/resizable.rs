use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::resizable;

pub(super) const STORY: Story = Story::component(
    "Resizable",
    Icon::PanelLeft,
    "Drag the divider or use the arrow keys to resize each panel.",
    resizable::render,
)
.controls(&[
    Control::Toggle("Vertical", false),
    Control::Toggle("Handle", true),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
