use crate::Story;
use crate::previews::spinner;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Spinner",
    Icon::Spinner,
    "Indicate that work is in progress.",
    spinner::render,
)
.passive();
