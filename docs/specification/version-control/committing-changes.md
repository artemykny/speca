# Committing selected changes

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Commit a file with later unstaged edits

**Given**

- The user staged a 7% rate in `tax.md`, then changed it to 8% and edited `cart.md` without staging either edit.

**When** the user commits the staged changes

**Then**

- The new commit changes only `tax.md` and sets the rate to 7%.
- The working copy of `tax.md` still shows 8%.
- The edit to `cart.md` remains unstaged.
