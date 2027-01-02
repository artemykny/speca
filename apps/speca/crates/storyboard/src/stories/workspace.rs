use crate::catalog::Story;
use components::Icon;
use fixtures::previews::workspace;

pub(super) const ENTITY: Story = Story::screen(
    "Entity",
    Icon::FileText,
    "The Payment form in its workspace, alongside the tree and inspector.",
    workspace::entity,
);

pub(super) const CHANGES: Story = Story::screen(
    "Changes",
    Icon::Branch,
    "An overview of changes across the guest checkout branch.",
    workspace::changes,
);

pub(super) const REVIEW: Story = Story::screen(
    "Review",
    Icon::GitDiff,
    "Proposed edits to the Payment form alongside their dependencies.",
    workspace::review,
);

#[cfg(all(test, debug_assertions))]
mod tests;
