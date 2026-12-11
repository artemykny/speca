# Committing selected changes

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Leave one edit out of a commit

**Given**

- The user has unstaged edits to `tax.md` and `cart.md`.

**When** the user stages `tax.md` in Speca

**Then**

- Only the edit to `tax.md` is staged.

**When** the user commits the staged changes

**Then**

- The new commit in branch history contains the `tax.md` edit.
- The `cart.md` edit remains in the worktree.
