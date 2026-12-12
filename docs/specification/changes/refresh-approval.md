# Approving refresh edits

## Sources

- [Refresh approval](../../product/changes/entity-refresh.md#approval)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)
- [Running an iteration](../../product/changes/propagation.md#running-an-iteration)

## Scenarios

### Apply a valid edit

**Given**

- A refresh has proposed a change to `tax.md` on `checkout`. Validation passed and the file on disk still matches the agent’s input.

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
