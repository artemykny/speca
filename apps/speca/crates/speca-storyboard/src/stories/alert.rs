use crate::Story;
use crate::previews::alert;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Alert",
    Icon::Info,
    "Communicate a status or a problem that needs attention.",
    alert::render,
)
.passive();
