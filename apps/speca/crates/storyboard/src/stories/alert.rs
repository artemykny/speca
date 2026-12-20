use crate::catalog::Story;
use components::Icon;
use fixtures::previews::alert;

pub(super) const STORY: Story = Story::component(
    "Alert",
    Icon::Info,
    "Communicate a status or a problem that needs attention.",
    alert::render,
)
.passive();
