# Stashing work in progress

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Set aside a tracked edit

**Given**

- `tax.md` is tracked and contains an uncommitted edit.

**When** the user stashes the edit in Speca

**Then**

- The worktree shows the committed content of `tax.md`.
- The stash contains the edit.

**When** the user applies the stash to the unchanged worktree

**Then**

- The edit is back in `tax.md`.
