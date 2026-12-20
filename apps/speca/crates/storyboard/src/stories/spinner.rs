use crate::catalog::Story;
use components::Icon;
use fixtures::previews::spinner;

pub(super) const STORY: Story = Story::component(
    "Spinner",
    Icon::Spinner,
    "Indicate that work is in progress.",
    spinner::render,
)
.passive();
