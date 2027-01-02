use crate::Story;
use crate::previews::toggle_group;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Toggle group",
    Icon::TextAlignCenter,
    "Choose an alignment and see its effect on the text.",
    toggle_group::render,
)
.controls(&[
    Control::Choice("Alignment", &["Left", "Center", "Right"], 0),
    Control::Toggle("Joined", false),
    Control::Toggle("Vertical", false),
]);

#[cfg(test)]
mod tests;
