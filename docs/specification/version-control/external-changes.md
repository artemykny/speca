# Detecting external Git changes

## Sources

- [External changes](../../product/version-control/git-operations.md#external-changes)
- [Worktrees](../../product/version-control/worktrees.md)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Entity and field versions](../../product/entities/versions.md)
- [Moves and renames](../../product/entities/structure.md#children)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)

## Scenarios

### Reconcile repository state

**Given**

- The user works with the same repository in Speca and a terminal.

**When** Speca checks the repository after a change in the terminal

**Then**

| Change outside Speca | When to check | Expected result |
| --- | --- | --- |
| Create `checkout` before opening Speca | Startup | `checkout` is available. |
| Delete the inactive local branch `archive` | While Speca is running | Speca no longer lists `archive` as a local branch. |
| Commit an edit to `tax.md` while Speca is in the background | Speca regains focus | History includes the new commit. |
| Remove the worktree of the non-default branch `checkout` | While Speca is running | `checkout` becomes inactive. |

### Reopen after a worktree disappears

**Given**

- `billing` and `checkout` were active when the user closed Speca.
- While Speca was closed, the user removed only the `checkout` worktree in Git. Both local branches still exist.

**When** the user reopens Speca

**Then**

- `billing` remains active.
- `checkout` is inactive and its history and entities are still available for inspection.

### Detect an uncommitted edit in one worktree

**Given**

- The active branches `billing` and `checkout` have clean worktrees with `tax.md` at 5%.
- An external editor saves a rate of 6% in the `billing` worktree while Speca is in the background.

**When** Speca regains focus

**Then**

- On `billing`, `tax.md` shows 6% and has a new entity version ID.
- The Git history of `billing` is unchanged.
- On `checkout`, `tax.md` retains its original content and version ID.

**When** the user stages `tax.md` in the `billing` worktree from a terminal while Speca is running

**Then**

- Speca shows the 6% rate as staged on `billing`.
- `tax.md` keeps the version ID from the edit.
- The staging area on `checkout` remains empty.

### Detect a move or rename outside Speca

**Given**

- `test-plan` references the `login` feature. A separate entity, `checklist`, references `login.limitations`.

**When** Speca detects a commit made outside the app

**Then**

- The original entity is gone.
- The reference in `test-plan` remains unresolved.
- The reference in `checklist` remains unresolved even though the replacement has a `limitations` field.
- Both dependents are invalid.

| Change in the commit | Expected replacement |
| --- | --- |
| Move the unchanged feature into `archive/` | `archive/login` has a new entity ID. |
| Rename the feature to `sign-in` and edit its contents | `sign-in` has a new entity ID. |
