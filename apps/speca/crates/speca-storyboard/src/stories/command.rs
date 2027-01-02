use crate::Story;
use crate::previews::command;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Command",
    Icon::Keyboard,
    "A searchable list of commands grouped by context.",
    command::render,
)
.cases(&["Default", "Empty"]);
