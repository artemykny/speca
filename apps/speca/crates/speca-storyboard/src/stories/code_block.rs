use crate::Story;
use crate::previews::code_block;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Code block",
    Icon::Code,
    "Inspect, wrap or copy a source excerpt.",
    code_block::render,
)
.controls(&[
    Control::Toggle("Line numbers", true),
    Control::Toggle("Small", false),
    Control::Toggle("Wrap", false),
    Control::Toggle("Destructive", false),
])
.cases(&["Source", "Changes"]);

#[cfg(test)]
mod tests;
