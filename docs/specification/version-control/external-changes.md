# Detecting external Git changes

## Sources

- [External changes](../../product/version-control/git-operations.md#external-changes)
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

### Detect an uncommitted edit in one worktree

**Given**

- The active branches `billing` and `checkout` each contain `tax.md` at 5%.
- An external editor saves a rate of 6% in the `billing` worktree while Speca is in the background.

**When** Speca regains focus

**Then**

- On `billing`, `tax.md` shows 6% and has a new entity version ID.
- The Git history of `billing` is unchanged.
- On `checkout`, `tax.md` retains its original content and version ID.

### Detect a move or rename outside Speca

**Given**

- `test-plan` references the file `login.md`.

**When** Speca detects a commit made outside the app

**Then**

- The original entity is gone.
- The reference in `test-plan` remains unresolved, leaving `test-plan` invalid.

| Change in the commit | Expected replacement |
| --- | --- |
| Move the unchanged file into `archive/` | `archive/login.md` has a new entity ID. |
| Rename the file to `sign-in.md` and edit its contents | `sign-in.md` has a new entity ID. |
