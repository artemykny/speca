use crate::Story;
use crate::previews::card;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Card",
    Icon::Box,
    "Group related information and actions.",
    card::render,
)
.controls(&[Control::Toggle("Compact", false)])
.passive();
