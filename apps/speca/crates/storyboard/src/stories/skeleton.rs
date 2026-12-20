use crate::catalog::Story;
use components::Icon;
use fixtures::previews::skeleton;

pub(super) const STORY: Story = Story::component(
    "Skeleton",
    Icon::Layers,
    "Reserve space for content while it loads.",
    skeleton::render,
)
.passive();
