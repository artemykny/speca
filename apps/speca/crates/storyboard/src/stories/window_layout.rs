use crate::catalog::Story;
use components::Icon;
use fixtures::previews::window_layout;

pub(super) const STORY: Story = Story::view(
    "Window layout",
    Icon::Grid,
    "The document and resizable sidebars share one window header.",
    window_layout::render,
)
.group("Window")
.composable()
.cases(&["Sidebars open", "Sidebars closed"]);

pub(super) const ACTIVITY_BAR: Story = Story::view(
    "Activity bar",
    Icon::Sidebar,
    "The selected activity marks the visible sidebar.",
    window_layout::activity_bar,
)
.group("Window")
.cases(&["Selected", "No selection"]);

pub(super) const TAB_BAR: Story = Story::view(
    "Tab bar",
    Icon::Tabs,
    "Open documents, unsaved changes and branch access.",
    window_layout::tab_bar,
)
.group("Window")
.cases(&["Default", "Unsaved", "Read-only", "Empty"]);

#[cfg(all(test, debug_assertions))]
mod tests;
