use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::card;

pub(super) const STORY: Story = Story::component(
    "Card",
    Icon::Box,
    "Group related information and actions.",
    card::render,
)
.controls(&[Control::Toggle("Compact", false)])
.passive();
