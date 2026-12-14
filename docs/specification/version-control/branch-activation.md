# Activating a Git branch

## Sources

- [Branch activation](../../product/version-control/branches.md#activation)
- [Default branch](../../product/version-control/repositories.md#default-branch)
- [Separate worktrees](../../product/version-control/worktrees.md)
- [Worktree preparation](../../product/version-control/worktrees.md#preparation)
- [Branch context](../../product/version-control/branch-context.md)
- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Inspect an inactive branch before activating it

**Given**

- The repository has an initial commit. The default branch `trunk` is checked out in the project directory.
- The inactive branch `main` has a saved `Tax rules` tab. The committed rate in `tax.md` is 5% on `trunk` and 6% on `main`.
- In the project directory, the user staged a rate of 7% and created an untracked `notes.md`.

**When** the user selects `main`

**Then**

- The user can inspect the history of `main`.
- The user can read the 6% rate in `tax.md` but cannot edit it.
- `main` remains inactive.

**When** the user activates `main`

**Then**

- The new `main` worktree is clean with the rate at 6% and no `notes.md`.
- The project directory stays on `trunk` with 7% staged and `notes.md` untracked.
- `main` becomes active only when the worktree is ready.
- The user can now edit `tax.md`.
- The saved `Tax rules` tab is open.

### Activate a clean checkout

**Given**

- The project directory is on the non-default branch `checkout` with no uncommitted changes.
- The default branch is `main`.

**When** the user activates `checkout`

**Then**

- The project directory is on `main`.
- `checkout` is active in a separate worktree.

### Move uncommitted changes to a separate worktree

**Given**

- The committed rate in `tax.md` is 5% on the default branch `main` and 6% on `checkout`.
- The project directory is on `checkout`. The user staged a change to 7%, edited the rate again to 8%, and created an untracked file, `notes.md`.

**When** the user requests activation of `checkout`

**Then**

- Speca stashes the staged edit, the unstaged edit, and `notes.md` before checking out `main`.
- Speca checks out `main` before creating the separate `checkout` worktree.

**When** Speca finishes restoring the stash

**Then**

- `checkout` is active.
- The project directory is clean on `main` with the rate at 5%.
- `main` remains inactive.
- In the separate `checkout` worktree, the staged rate is 7% and the working copy shows 8%.
- `notes.md` is untracked in the `checkout` worktree.
- The temporary stash is gone.

### Reject activation of the default branch

**Given**

- `origin/HEAD` identifies `origin/trunk`.

**When** the user tries to activate `trunk`

**Then**

- The default branch `trunk` remains inactive.
- The same branch stays checked out in the project directory.
- Speca creates no stash.

| Checked-out branch | Initial worktree state | State after the attempt |
| --- | --- | --- |
| `trunk` | Clean | The worktree stays clean. |
| `checkout` | Clean | The worktree stays clean. |
| `checkout` | Staged edit to `tax.md` | The edit stays staged. |
| `checkout` | Unstaged edit to `tax.md` | The edit stays unstaged. |
| `checkout` | Untracked `notes.md` | `notes.md` stays untracked. |

### Retry worktree creation

**Given**

- The project directory is on `main`. Speca cannot create a worktree for `checkout`.

**When** the user tries to activate `checkout`

**Then**

- `checkout` stays inactive.

**When** the user retries activation after resolving the problem

**Then**

- `checkout` becomes active in its own worktree.

### Retry a failed restore

**Given**

- During activation, Speca created the repository’s only stash with a staged edit to `tax.md` and an untracked `notes.md`. It then created the `checkout` worktree.
- `checkout` has a saved `Tax rules` tab.

**When** restoring the stash fails

**Then**

- `checkout` stays inactive.
- The stash still contains the edit to `tax.md` and the untracked `notes.md`.

**When** the user stashes an edit to `cart.md` on another branch in the same repository

**Then**

- The user’s stash is now the newest of the two.

**When** the user retries activation after resolving the problem

**Then**

- Speca reuses the `checkout` worktree from the first attempt.
- The edit to `tax.md` is staged there.
- `notes.md` is untracked there.
- Only the user’s stash remains. It still contains the edit to `cart.md`.
- `cart.md` is unchanged in the `checkout` worktree.
- `checkout` becomes active with `Tax rules` open.

**When** the user opens `checkout` again

**Then**

- The original worktree is still the only one for `checkout`.
- The same tabs are open.
