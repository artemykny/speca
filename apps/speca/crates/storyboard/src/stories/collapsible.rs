use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::collapsible;

pub(super) const STORY: Story = Story::component(
    "Collapsible",
    Icon::ChevronDown,
    "Show or hide a list of changed files.",
    collapsible::render,
)
.controls(&[Control::Toggle("Expanded", false)]);

#[cfg(all(test, debug_assertions))]
mod tests;
