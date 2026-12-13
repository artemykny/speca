# Approving refresh edits

## Sources

- [Refresh approval](../../product/changes/refresh.md#approval)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)
- [Worktrees](../../product/version-control/worktrees.md)

## Scenarios

### Apply a valid edit

**Given**

- A refresh on the `checkout` branch has proposed a change to `tax.md`. Validation passed and the file on disk still matches the agent’s input.

**When** the user approves the edit

**Then**

- The revised `tax.md` appears in the `checkout` worktree.

### Block a cycle

**Given**

- `checkout-tests` depends on `checkout`. A proposed refresh would make `checkout` depend on `checkout-tests`.

**When** validation rejects the proposed dependency during approval

**Then**

- The user can inspect the validation error.
- The dependencies of `checkout` still exclude `checkout-tests`.
