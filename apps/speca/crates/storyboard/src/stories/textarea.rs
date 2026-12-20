use super::input;
use crate::catalog::Story;
use components::Icon;
use fixtures::previews::textarea;

pub(super) const STORY: Story = Story::component(
    "Textarea",
    Icon::TextAlignLeft,
    "Write a description across multiple lines.",
    textarea::render,
)
.controls(input::STATES);

#[cfg(test)]
mod tests;
