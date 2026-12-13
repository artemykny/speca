# Branch context

A branch’s context consists of its open tabs. Switching between active branches saves the current branch’s context and restores the selected branch’s context.

Saved contexts survive Speca restarts. Activating a branch restores any saved tabs. Speca clears those tabs when [closure or deletion](branches.md#closure-and-deletion) succeeds.

## Agents and reviews

When the user switches branches, running agents continue in their original [worktrees](worktrees.md) and pending reviews remain available. Closing a branch clears its pending reviews.

When the [default branch](branches.md#activation) is the [merge](branches.md#merges) source, it keeps its open tabs and pending reviews. For an active source branch, Speca clears pending reviews only after the merge and worktree removal both succeed.

Closing Speca stops all running agents. The user can resume the same sessions after reopening the app.
