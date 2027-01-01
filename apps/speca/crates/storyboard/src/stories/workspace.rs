use crate::catalog::Story;
use components::Icon;

pub(super) const STORY: Story = Story::screen(
    "Workspace screen",
    Icon::Sidebar,
    "Inspect branches, edit or refresh an entity, or ask the workspace agent. Git and agent actions are simulated.",
    fixtures::WORKSPACE,
)
.cases(&[
    "Shop design",
    "Field dependencies",
    "Go shop",
    "Inactive branch",
    "Activation failed",
    "Merge failed",
    "Worktree removal failed",
    "After restart",
    "Unsaved files",
    "Entity comments",
    "Refresh feedback",
    "Review edits",
    "Review code",
    "Review package",
    "Review without edits",
    "Refresh failed",
    "Approval blocked",
    "Automatic retry",
    "Propagate edits",
    "External update",
    "Current iteration",
    "Refresh conflict",
    "Child actions",
    "Entity search",
    "Entity types",
    "Type packages",
    "Package update",
    "Blocked package update",
]);
