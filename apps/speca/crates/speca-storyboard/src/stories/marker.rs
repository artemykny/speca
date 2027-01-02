use crate::Story;
use crate::previews::marker;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Marker",
    Icon::CheckCircle,
    "Mark a milestone or separate groups of messages.",
    marker::render,
)
.passive();
