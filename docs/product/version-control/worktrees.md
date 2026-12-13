# Worktrees

Each [active branch](branches.md#activation) has a separate Git worktree with its own files and staging area.

Speca keeps uncommitted changes by default.

## Preparation

To activate a branch, Speca creates a worktree or reuses one it already manages for that branch.

If the branch being activated is checked out in the project directory, Speca stashes any uncommitted changes, including untracked files. It checks out the [default branch](repositories.md#default-branch) in the project directory before creating the separate worktree for the requested branch.

If Speca created a stash, it restores the changes in the new worktree, preserving which edits were staged. If restoration fails, the branch stays inactive and Speca keeps the stash. Speca removes the stash after a successful restore.

## Removal

Removing a worktree with uncommitted changes requires the user’s explicit confirmation to discard them.
