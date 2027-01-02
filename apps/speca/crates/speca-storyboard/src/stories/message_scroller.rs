use crate::Story;
use crate::previews::message_scroller;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Message scroller",
    Icon::ArrowDown,
    "Scroll through a conversation with optional shortcuts to the first and last message.",
    message_scroller::render,
)
.controls(&[Control::Toggle("Jump buttons", true)])
.passive();

#[cfg(test)]
mod tests;
