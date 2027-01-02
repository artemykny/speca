use crate::Story;
use crate::previews::left_sidebar;
use components::Icon;
use storyboard::Scenario;

pub(super) const SCENARIO: Story = Story::scenario(
    "Commit and merge",
    Icon::Branch,
    "Commit the guest checkout changes, then merge the branch into main.",
    left_sidebar::scenario,
    &Scenario::new([
        ("Staged changes", &[("Commit", 2), ("Omit message", 1)]),
        ("Missing message", &[("Add message", 0)]),
        ("Committed", &[("Merge branch", 3)]),
        (
            "Merge into main",
            &[
                ("Merge succeeds", 5),
                ("Merge fails", 4),
                ("Cancel merge", 6),
            ],
        ),
        ("Merge failed", &[("Retry merge", 3)]),
        ("Merged into main", &[]),
        ("Merge canceled", &[]),
    ]),
);

pub(super) const WORKSPACE: Story = Story::view(
    "Workspace",
    Icon::Folder,
    "Active branches above the workspace files.",
    left_sidebar::workspace,
)
.group("Sidebar")
.composable();

pub(super) const ACTIVE_BRANCHES: Story = Story::view(
    "Active branches",
    Icon::Branch,
    "Pending and completed updates on each active branch.",
    left_sidebar::active_branches,
)
.group("Sidebar")
.cases(&["Expanded", "Collapsed"]);

pub(super) const FILES: Story = Story::view(
    "File tree",
    Icon::Folder,
    "Workspace files, selected entities and external sources.",
    left_sidebar::files,
)
.group("Sidebar")
.cases(&["Expanded", "Collapsed"]);

pub(super) const CHANGES: Story = Story::view(
    "Changes sidebar",
    Icon::GitDiff,
    "Changes by iteration, with dependencies waiting for review.",
    left_sidebar::changes,
)
.group("Sidebar")
.composable()
.cases(&["Default", "Empty"]);

pub(super) const COMMIT: Story = Story::view(
    "Commit",
    Icon::CheckCircle,
    "Commit message and actions above the file list.",
    left_sidebar::commit,
)
.group("Sidebar")
.composable()
.cases(&["Default", "Invalid message"]);

pub(super) const COMMIT_FILES: Story = Story::view(
    "Commit files",
    Icon::GitDiff,
    "Staged and unstaged files with change indicators.",
    left_sidebar::commit_files,
)
.group("Sidebar")
.cases(&["Expanded", "Collapsed", "Clean"]);

pub(super) const BRANCHES: Story = Story::view(
    "Branches",
    Icon::Branch,
    "Local branches and the selected branch’s history.",
    left_sidebar::branches,
)
.group("Sidebar")
.composable()
.cases(&["Expanded", "Collapsed"]);

pub(super) const HISTORY: Story = Story::view(
    "Commit history",
    Icon::GitCommit,
    "Commit subjects, authors and affected files.",
    left_sidebar::history,
)
.group("Sidebar")
.cases(&["Default", "Expanded commit"]);

pub(super) const NEW_BRANCH: Story = Story::view(
    "New branch",
    Icon::Branch,
    "Branch name, starting branch and validation message.",
    left_sidebar::new_branch,
)
.group("Sidebar")
.cases(&["Default", "Invalid name"]);

pub(super) const MERGE: Story = Story::view(
    "Merge branch",
    Icon::Branch,
    "Merge destination and summary, or a failure with a retry action.",
    left_sidebar::merge,
)
.group("Sidebar")
.cases(&["Default", "Error"]);

pub(super) const BRANCH_ERROR: Story = Story::view(
    "Branch error",
    Icon::Warning,
    "Branch warning popover and recovery action.",
    left_sidebar::branch_error,
)
.group("Sidebar")
.cases(&["Activation", "Worktree removal"]);

#[cfg(all(test, debug_assertions))]
mod tests;
