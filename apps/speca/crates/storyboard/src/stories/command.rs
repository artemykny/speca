use crate::catalog::Story;
use components::Icon;
use fixtures::previews::command;

pub(super) const STORY: Story = Story::component(
    "Command",
    Icon::Keyboard,
    "A searchable list of commands grouped by context.",
    command::render,
)
.cases(&["Default", "Empty"]);
