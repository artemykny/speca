use crate::Story;
use crate::previews::resizable;
use components::Icon;
use storyboard::Control;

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
