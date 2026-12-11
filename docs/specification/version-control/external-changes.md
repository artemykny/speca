# Detecting external Git changes

## Sources

- [External changes](../../product/version-control/git-operations.md#external-changes)

## Scenarios

### Reconcile repository state

**Given**

- The user works with the same repository in Speca and a terminal.

**When** Speca checks the repository after a change in the terminal

**Then**

| Change outside Speca | When to check | Expected result |
| --- | --- | --- |
| Create `checkout` before opening Speca | Startup | `checkout` is available. |
| Commit an edit to `tax.md` while Speca is in the background | Speca regains focus | History includes the new commit. |
| Remove the worktree of the non-default branch `checkout` | While Speca is running | `checkout` becomes inactive. |
