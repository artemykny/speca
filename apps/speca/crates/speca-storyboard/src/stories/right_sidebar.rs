use crate::Story;
use crate::previews::right_sidebar;
use components::Icon;

pub(super) const STORY: Story = Story::view(
    "Inspector",
    Icon::Info,
    "Entity status, custom content and versioned references in the right sidebar.",
    right_sidebar::render,
)
.group("Sidebar")
.composable()
.cases(&[
    "Outdated",
    "Fresh",
    "Field references",
    "Invalid",
    "Proposed changes",
]);

#[cfg(all(test, debug_assertions))]
mod tests;
