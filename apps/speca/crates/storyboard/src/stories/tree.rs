use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::tree;

pub(super) const STORY: Story = Story::component(
    "Tree",
    Icon::Folder,
    "Use the arrow keys to browse a hierarchy and Enter to select a page.",
    tree::render,
)
.controls(&[
    Control::Toggle("Expanded", true),
    Control::Choice("Selected page", tree::PAGES, 0),
]);

#[cfg(test)]
mod tests;
