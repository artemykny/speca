use crate::catalog::Story;
use components::Icon;
use fixtures::previews::marker;

pub(super) const STORY: Story = Story::component(
    "Marker",
    Icon::CheckCircle,
    "Mark a milestone or separate groups of messages.",
    marker::render,
)
.passive();
