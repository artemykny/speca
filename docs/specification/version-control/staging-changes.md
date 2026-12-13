# Staging changes in a branch’s worktree

## Sources

- [Worktrees](../../product/version-control/worktrees.md)
- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Stage different versions of the same file

**Given**

- The active branches `billing` and `checkout` both have a committed rate of 5% in `tax.md`.
- On `billing`, the user changed the rate to 6% and edited `cart.md`. Both edits are unstaged.
- On `checkout`, the user staged a rate of 7% and then changed it to 8% without staging it again.

**When** the user stages `tax.md` on `billing`

**Then**

- The staging area on `billing` contains only the change to 6%.
- The edit to `cart.md` remains unstaged on `billing`.
- On `checkout`, the staged rate is still 7%.
- The working copy on `checkout` still shows 8%.
