use crate::Story;
use crate::previews::tree;
use components::Icon;
use storyboard::Control;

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
