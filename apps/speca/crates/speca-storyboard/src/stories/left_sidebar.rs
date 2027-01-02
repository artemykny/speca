use crate::Story;
use crate::previews::left_sidebar::{
    self, Activation, CommitStep, MergeStep, activation, commit_step, merge_step,
};
use components::Icon;
use storyboard::scenario;

pub(super) const ACTIVATE: Story = scenario!(
    "Activate a branch",
    Icon::Branch,
    "Inspect guest-checkout in Branches and activate it for editing.",
    "Inactive branch" => activation(Activation::Inspect), [("Right-click guest-checkout", 1)];
    "Branch menu" => activation(Activation::Menu), [("Activate", 3), ("Activation fails", 2)];
    "Activation failed" => activation(Activation::Failed), [("Retry", 3)];
    "Active branch" => activation(Activation::Active), [];
);

pub(super) const COMMIT_SCENARIO: Story = scenario!(
    "Commit changes",
    Icon::CheckCircle,
    "Stage the Payment form and Receipt, then commit both changes on guest-checkout.",
    "Unstaged changes" => commit_step(CommitStep::Unstaged), [("Stage both files", 1)];
    "Staged changes" => commit_step(CommitStep::Staged), [("Enter message", 3), ("Omit message", 2)];
    "Missing message" => commit_step(CommitStep::Invalid), [("Add message", 3)];
    "Ready to commit" => commit_step(CommitStep::Ready), [("Commit", 4)];
    "Working tree clean" => commit_step(CommitStep::Clean), [];
);

pub(super) const MERGE_SCENARIO: Story = scenario!(
    "Merge a branch",
    Icon::Branch,
    "Inspect the guest checkout commit and merge guest-checkout into main.",
    "Committed changes" => merge_step(MergeStep::History), [("Merge branch", 1)];
    "Merge into main" => merge_step(MergeStep::Choose), [
        ("Merge succeeds", 3), ("Merge fails", 2), ("Cancel merge", 0),
    ];
    "Merge failed" => merge_step(MergeStep::Failed), [("Retry merge", 3), ("Cancel merge", 0)];
    "Merged into main" => merge_step(MergeStep::Merged), [];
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
