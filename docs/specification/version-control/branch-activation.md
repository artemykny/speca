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

### Move uncommitted changes to a separate worktree

**Given**

- The committed rate in `tax.md` is 5% on the default branch `main` and 6% on `checkout`.
- The project directory is on `checkout`. The user staged a change to 7%, edited the rate again to 8%, and created an untracked file, `notes.md`.

**When** the user activates `checkout`

**Then**

- The project directory is clean on `main` with the rate at 5%.
- In the separate `checkout` worktree, the staged rate is 7% and the working copy shows 8%.
- `notes.md` is untracked in the `checkout` worktree.
- The temporary stash is gone.

### Activate the default branch first

**Given**

- The project directory is on `checkout`.

**When** the user tries to activate the default branch `main`

**Then**

| Worktree state | Expected result |
| --- | --- |
| Clean | Speca activates `main` in the project directory. |
| Unstaged edit to `tax.md` | Speca shows an error about uncommitted changes. `main` stays inactive. The project directory stays on `checkout` with the edit intact and no new stash. |

### Retry a failed restore

**Given**

- During activation, Speca stashed the user's edit to `tax.md` and created the `checkout` worktree.

**When** restoring the stash fails

**Then**

- `checkout` stays inactive.
- The stash still contains the edit to `tax.md`.

**When** the user retries activation after resolving the problem

**Then**

- `checkout` becomes active with the edit to `tax.md` restored.

**When** the user opens `checkout` again

**Then**

- The original worktree is still the only one for `checkout`.
- The same tabs are open.
