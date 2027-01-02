use crate::Story;
use crate::previews::tabs;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Tabs",
    Icon::Tabs,
    "Tab selection, underline styling and document controls.",
    tabs::render,
)
.cases(&["Default", "Line", "Documents"])
.controls(&[Control::Choice(
    "Selected tab",
    &["First", "Second", "Third"],
    0,
)]);

#[cfg(test)]
mod tests;
