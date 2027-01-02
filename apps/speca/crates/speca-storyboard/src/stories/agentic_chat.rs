use crate::Story;
use crate::previews::agentic_chat;
use components::Icon;
use storyboard::Scenario;

pub(super) const SCENARIO: Story = Story::scenario(
    "Ask the agent",
    Icon::Chat,
    "Ask for a summary of the Payment form and resume an interrupted reply.",
    agentic_chat::scenario,
    &Scenario::new([
        ("New conversation", &[("Summarize this screen", 1)]),
        (
            "Thinking",
            &[("Agent replies", 3), ("Reply interrupted", 2)],
        ),
        ("Interrupted", &[("Resume", 1)]),
        ("Summary ready", &[]),
    ]),
);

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
