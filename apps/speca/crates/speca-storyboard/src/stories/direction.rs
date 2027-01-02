use crate::Story;
use crate::previews::direction;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Direction",
    Icon::ArrowRight,
    "Compare the layout and navigation of left-to-right and right-to-left controls.",
    direction::render,
);
