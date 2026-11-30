# Branches

A branch in Speca is a Git branch. The `main` branch is always active and uses the project directory as its worktree. After the first commit, Speca can activate other branches, each with its own worktree.

Active branches persist across Speca restarts. Tabs and work sessions follow the [branch context](branch-context.md).

## Create a branch

Creating a branch uses the Git branch name entered by the user and creates its worktree. A name conflict requires a different name before creation.

## Select or activate an existing Git branch

Selecting an inactive Git branch shows its history. The branch stays inactive until the user activates it.

Making a branch active requires an explicit user action that creates its worktree and opens its context.

When a Git branch already has a Speca worktree, opening it returns to that context instead of creating another worktree.

Activation completes when the worktree is ready. Failed worktree preparation can be retried.

## Merge a branch

Merging applies the source Git branch's committed changes to the target. If the source is an active branch other than `main`, Speca removes its worktree. That branch becomes inactive and remains available to inspect or activate again.

If merging fails, keep the source worktree. If worktree removal fails after a successful merge, keep the branch active and allow retrying removal without repeating the merge.

## Close or delete a branch

Only branches other than `main` can be closed or deleted. Closing a branch removes its worktree and makes it inactive. Its Git branch remains available for later activation.

Closing or deleting the current branch switches to another active branch.

Uncommitted work is kept by default. Removing a worktree with uncommitted changes requires explicit confirmation to discard those changes.
