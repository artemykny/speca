use crate::Story;
use crate::previews::skeleton;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Skeleton",
    Icon::Layers,
    "Reserve space for content while it loads.",
    skeleton::render,
)
.passive();
