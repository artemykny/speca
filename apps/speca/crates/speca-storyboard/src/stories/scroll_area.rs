use crate::Story;
use crate::previews::scroll_area;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Scroll area",
    Icon::ArrowDown,
    "Scroll through a list with the wheel, keyboard or scrollbar.",
    scroll_area::render,
)
.passive();
