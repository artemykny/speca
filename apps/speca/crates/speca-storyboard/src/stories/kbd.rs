use crate::Story;
use crate::previews::kbd;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Kbd",
    Icon::Keyboard,
    "Show the keys for a shortcut.",
    kbd::render,
)
.passive();
