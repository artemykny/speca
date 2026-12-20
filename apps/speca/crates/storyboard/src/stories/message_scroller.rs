use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::message_scroller;

pub(super) const STORY: Story = Story::component(
    "Message scroller",
    Icon::ArrowDown,
    "Follow new messages or jump to either end of the conversation.",
    message_scroller::render,
)
.controls(&[Control::Toggle("Follow new messages", false)]);

#[cfg(test)]
mod tests;
