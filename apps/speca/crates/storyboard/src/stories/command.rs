use crate::catalog::Story;
use components::Icon;
use fixtures::previews::command;

pub(super) const STORY: Story = Story::component(
    "Command",
    Icon::Keyboard,
    "Search workspace actions and run the highlighted command.",
    command::render,
);
