use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::message;

pub(super) const STORY: Story = Story::component(
    "Message",
    Icon::Chat,
    "Group conversation content with the sender, avatar and time.",
    message::render,
)
.controls(&[
    Control::Toggle("Avatar", true),
    Control::Toggle("Timestamps", true),
])
.passive();
