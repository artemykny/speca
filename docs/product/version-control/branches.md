# Branches

A branch in Speca is a Git branch. Speca uses the name the user enters for a new branch and creates its [worktree](worktrees.md). If the name is already in use, the user must choose another before creation.

## Activation

Users can select an inactive branch and inspect its Git history and [entities](../entities/structure.md) without activating it. Editing entities requires an active branch.

The [default branch](repositories.md#default-branch) is always inactive and cannot be activated. After the first commit, users can activate any other branch.

Once the [worktree is ready](worktrees.md#preparation), Speca marks the branch active and opens its [context](branch-context.md). If preparation fails, the user can retry activation. Active branches stay active across Speca restarts.

## Work in progress

While an [entity refresh](../changes/entity-refresh.md) or [propagation](../changes/propagation.md) runs on a branch, Speca blocks closure, deletion, and merges into or out of that branch. The running operation continues.

## Closure and deletion

Only non-default branches can be closed or deleted. Closing a branch [removes its worktree](worktrees.md#removal) and makes it inactive. The Git branch remains available for reactivation. Deleting a branch removes it from the local repository.

Speca selects the default branch before closing or deleting the current branch. If closure requires confirmation, Speca waits for it before switching. A failed closure leaves the worktree and its edits intact.

## Merges

A merge applies the source branch’s committed changes to the target. The default branch can be the source or the target. If the merge fails, Speca keeps the source worktree.

After a successful merge from an active branch, Speca removes that branch’s worktree. The branch becomes inactive only when removal succeeds. Users can then inspect or reactivate it. If removal fails, users can retry removal without repeating the merge.
