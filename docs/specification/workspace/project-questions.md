# Asking questions about the project

## Sources

- [Agent engine](../../product/agents/engine.md)
- [Agent roles](../../product/agents/roles.md)
- [Agents and reviews](../../product/version-control/branch-context.md#agents-and-reviews)
- [Worktrees](../../product/version-control/worktrees.md)

## Scenarios

### Locate a constraint

**Given**

- The `checkout` brief requires a tax estimate before payment on `billing` and after payment on `receipts`. Both branches are active.

**When** the user asks the Explorer on `billing` when to show estimated tax

**Then**

- The Explorer uses Codex to inspect the `billing` worktree.

**When** the user switches to `receipts` before the Explorer reads the brief

**Then**

- The Explorer answers that the estimate belongs before payment.
