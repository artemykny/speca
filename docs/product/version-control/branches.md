# Branches

A branch in Speca is a Git branch. Speca determines an existing repository’s default branch in the following order.

1. If `origin/HEAD` identifies a branch, use that branch.
2. If exactly one of `main` and `master` exists locally, use it.
3. If neither exists locally and `init.defaultBranch` names an existing local branch, use that branch.
4. Otherwise, ask the user to choose a branch and remember their choice for this repository.

When you open an existing repository, Speca selects the branch checked out in the project directory. If it is the default branch, it is active and uses the project directory as its worktree. If another branch is checked out there, Speca shows that branch as inactive.

After the first commit, Speca can activate other branches, each with its own worktree.

Active branches persist across Speca restarts. Tabs and work sessions follow the [branch context](branch-context.md).

While an [entity refresh](../changes/entity-refresh.md) or [propagation](../changes/propagation.md) runs on a branch, Speca blocks closure, deletion and merges into or out of that branch. The operation in progress continues.

## Create a branch

Creating a branch uses the Git branch name entered by the user and creates its worktree. A name conflict requires a different name before creation.

## Select or activate an existing Git branch

Selecting an inactive Git branch shows its history. The branch stays inactive until the user activates it.

To activate a branch, Speca creates a worktree or reuses one it already manages for that branch. Once the worktree is ready, Speca marks the branch active and opens its context. If preparation fails, you can retry activation.

Suppose `main` is the default branch and `feature` is checked out in the project directory. To activate `feature`, Speca takes these steps.

1. Stash any uncommitted changes on `feature`, including untracked files.
2. Check out `main` in the project directory.
3. Create a separate worktree for `feature`.
4. If step 1 created a stash, restore it in the new worktree, preserving which edits were staged. Remove the stash only after restoration succeeds.

If you try to activate `main` first, Speca checks the worktree. If `feature` has uncommitted changes, Speca shows an error explaining why activation is blocked and leaves the checkout untouched. Otherwise, Speca checks out `main` in the project directory.

## Merge a branch

Merging applies the source Git branch's committed changes to the target. If the source is an active branch other than the default branch, Speca removes its worktree. That branch becomes inactive and remains available to inspect or activate again.

If merging fails, keep the source worktree. If worktree removal fails after a successful merge, keep the branch active and allow retrying removal without repeating the merge.

## Close or delete a branch

Only branches other than the default branch can be closed or deleted. Closing a branch removes its worktree and makes it inactive. Its Git branch remains available for later activation.

Before closing or deleting the current branch, Speca switches to the default branch. If closing requires confirmation, Speca waits for it before switching. A failed closure leaves the worktree and its edits intact.

Uncommitted work is kept by default. Removing a worktree with uncommitted changes requires explicit confirmation to discard those changes.
