use crate::Story;
use crate::previews::agentic_chat::{
    self,
    Conversation::{Complete, Empty, Interrupted, Thinking},
    conversation, panel,
};
use app::views::agentic_chat::workspace::Mode;
use components::Icon;
use storyboard::{scenario, view};

pub(super) const SCENARIO: Story = scenario!(
    "Ask the agent",
    Icon::Chat,
    "Ask for a summary of the Payment form and resume an interrupted reply.",
    "New conversation" => panel(Mode::Tab, Empty), [("Summarize this screen", 1)];
    "Thinking" => panel(Mode::Tab, Thinking), [("Agent replies", 3), ("Reply interrupted", 2)];
    "Interrupted" => panel(Mode::Tab, Interrupted), [("Resume", 1)];
    "Summary ready" => panel(Mode::Tab, Complete), [];
);

pub(super) const STORY: Story = view!(
    "Agent chat",
    Icon::Chat,
    "The conversation and prompt share a resizable panel or a full tab.",
    "Popup" => panel(Mode::Popup, Complete),
    "Wide" => panel(Mode::Wide, Complete),
    "Tab" => panel(Mode::Tab, Complete),
)
.group("Agent")
.composable();

pub(super) const CONVERSATION: Story = view!(
    "Conversation",
    Icon::ChatCircle,
    "Questions, replies and their status in a scrolling conversation.",
    "Default" => conversation(Complete),
    "Thinking" => conversation(Thinking),
    "Interrupted" => conversation(Interrupted),
    "Empty" => conversation(Empty),
)
.group("Agent");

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
