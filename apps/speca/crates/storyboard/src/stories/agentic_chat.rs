use crate::catalog::Story;
use components::Icon;
use fixtures::previews::agentic_chat;

pub(super) const STORY: Story = Story::view(
    "Agent chat",
    Icon::Chat,
    "The conversation and prompt share a resizable panel or a full tab.",
    agentic_chat::render,
)
.group("Agent")
.composable()
.cases(&["Popup", "Wide", "Tab"]);

pub(super) const CONVERSATION: Story = Story::view(
    "Conversation",
    Icon::ChatCircle,
    "Questions, replies and their status in a scrolling conversation.",
    agentic_chat::conversation,
)
.group("Agent")
.cases(&["Default", "Thinking", "Interrupted", "Empty"]);

pub(super) const PROMPT: Story = Story::view(
    "Agent prompt",
    Icon::ArrowUp,
    "The chat composer with model controls, queued messages and attachments.",
    agentic_chat::prompt,
)
.group("Agent")
.cases(&["Default", "Working", "Queued", "Attachments", "Commands"]);

pub(super) const MINIMIZED: Story = Story::view(
    "Minimized agent",
    Icon::Minus,
    "The launcher and conversation status at the bottom of the document.",
    agentic_chat::bar,
)
.group("Agent")
.cases(&["Collapsed", "Launcher", "Unread", "Working"]);

#[cfg(all(test, debug_assertions))]
mod tests;
