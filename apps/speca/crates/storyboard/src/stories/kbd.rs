use crate::catalog::Story;
use components::Icon;
use fixtures::previews::kbd;

pub(super) const STORY: Story = Story::component(
    "Kbd",
    Icon::Keyboard,
    "Show the keys for a shortcut.",
    kbd::render,
)
.passive();
