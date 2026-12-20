use crate::catalog::Story;
use components::Icon;
use fixtures::previews::direction;

pub(super) const STORY: Story = Story::component(
    "Direction",
    Icon::ArrowRight,
    "Compare the layout and navigation of left-to-right and right-to-left controls.",
    direction::render,
);
