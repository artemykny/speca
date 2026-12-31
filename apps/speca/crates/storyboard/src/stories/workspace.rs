use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::screen(
    "Workspace screen",
    Icon::Sidebar,
    "Inspect branches, edit entities or ask the workspace agent. Git operations and replies are simulated.",
    fixtures::WORKSPACE,
)
.cases(&[
    "Shop design",
    "Go shop",
    "Inactive branch",
    "Activation failed",
    "After restart",
    "Unsaved files",
]);
