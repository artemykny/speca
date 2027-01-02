use super::input;
use crate::Story;
use crate::previews::textarea;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Textarea",
    Icon::TextAlignLeft,
    "Write a description across multiple lines.",
    textarea::render,
)
.controls(input::STATES);

#[cfg(test)]
mod tests;
