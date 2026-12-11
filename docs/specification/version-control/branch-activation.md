# Activating a Git branch

## Sources

- [Selecting or activating a branch](../../product/version-control/branches.md#select-or-activate-an-existing-git-branch)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Inspect an inactive branch before activating it

**Given**

- `main` is active and contains the initial commit. The inactive branch `checkout` has a saved `Tax rules` tab.

**When** the user selects `checkout`

**Then**

- The user can inspect the history of `checkout`.
- `checkout` remains inactive.

**When** the user activates `checkout`

**Then**

- `checkout` has its own worktree.
- `checkout` becomes active only when the worktree is ready.
- The saved `Tax rules` tab is open.

### Project directory on a non-default branch

**Given**

- `main` is the default branch. The project directory has `checkout` checked out with an uncommitted edit to `tax.md`.

**When** the user activates a branch

**Then**

| Requested branch | Expected worktrees |
| --- | --- |
| `main` | The project directory is on `main`. |
| `checkout` | The project directory is on `main`. Only the separate `checkout` worktree contains the uncommitted edit to `tax.md`. |

### Retry preparation

**Given**

- The first attempt to prepare the `checkout` worktree failed. The problem is now resolved.

**When** the user retries activation

**Then**

- `checkout` becomes active once preparation succeeds.

**When** the user opens `checkout` again

**Then**

- The original worktree is still the only one for `checkout`.
- The same tabs are open.
