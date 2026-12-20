use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::accordion;

pub(super) const STORY: Story = Story::component(
    "Accordion",
    Icon::Layers,
    "Expand a section to read its answer.",
    accordion::render,
)
.controls(&[
    Control::Choice("Section", &["Changes", "Review", "None"], 0),
    Control::Toggle("Disable second", false),
]);

#[cfg(test)]
mod tests;
