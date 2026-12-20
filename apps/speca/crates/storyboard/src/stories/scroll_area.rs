use crate::catalog::Story;
use components::Icon;
use fixtures::previews::scroll_area;

pub(super) const STORY: Story = Story::component(
    "Scroll area",
    Icon::ArrowDown,
    "Scroll through a list with the wheel, keyboard or scrollbar.",
    scroll_area::render,
)
.passive();
