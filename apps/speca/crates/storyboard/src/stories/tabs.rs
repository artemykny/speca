use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::tabs;

pub(super) const STORY: Story = Story::component(
    "Tabs",
    Icon::Tabs,
    "Switch between related views in the same space.",
    tabs::render,
)
.cases(&["Playground", "Documents"])
.controls(&[
    Control::Choice("Variant", &["Default", "Line"], 0),
    Control::Choice("Selected tab", tabs::LABELS, 0),
]);

#[cfg(test)]
mod tests;
