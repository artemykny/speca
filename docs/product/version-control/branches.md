# Branches

A branch in Speca is a Git branch.

## Creation

The user names the new branch. If the name is already in use, the user must choose another.

Speca creates the branch at the latest commit on the selected branch. Uncommitted changes stay in the original [worktree](worktrees.md). Speca [activates](#activation) the new branch, then selects it.

## Activation

Users can select an inactive branch and inspect its Git history and [entities](../entities/structure.md) without activating it. Editing entities requires an active branch.

The [default branch](repositories.md#default-branch) is always inactive and cannot be activated. After the first commit, users can activate any other branch.

Once the [worktree is ready](worktrees.md#preparation), Speca marks the branch active and opens its [context](branch-context.md). If preparation fails, the user can retry activation. Active branches stay active across Speca restarts.

## Work in progress

Speca blocks closure, deletion, and merges into or out of a branch while any [agent](../agents/roles.md) runs there, including the Planner. [Propagation](../changes/propagation.md#iterations) blocks the same operations until it finishes or the user cancels it, even while waiting for approval, conflict resolution, or a retry.

A blocked attempt leaves the work in progress intact. Outside propagation, pending reviews and [refresh retries](../changes/refresh.md#retries) alone do not block these operations.

## Closure and deletion

Only non-default branches can be closed or deleted. Closing a branch [removes its worktree](worktrees.md#removal) and makes it inactive. The Git branch remains available for reactivation. Deleting a branch removes it from the local repository.

Speca selects the default branch before closing or deleting the current branch. If closure requires confirmation, Speca waits for it before switching. A failed closure leaves the worktree and its edits intact.

## Merges

A merge applies the source branch’s committed changes to the target. The default branch can be the source or the target. If the merge fails, Speca keeps the source worktree.

After a successful merge from an active branch, Speca removes that branch’s worktree. The branch becomes inactive only when removal succeeds. Users can then inspect or reactivate it. If removal fails, users can retry removal without repeating the merge.
