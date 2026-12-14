# Approving a propagation iteration

## Sources

- [Iteration approval](../../product/changes/propagation.md#approval)
- [Propagation eligibility](../../product/changes/propagation.md#eligibility)
- [Propagation iterations](../../product/changes/propagation.md#iterations)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Refresh retries](../../product/changes/refresh.md#retries)
- [Refresh conflicts](../../product/changes/refresh.md#conflicts)
- [Entity freshness](../../product/entities/freshness.md)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)

## Scenarios

### Choose who approves

**Given**

- All refreshes in an iteration with `checkout` and `invoice` succeeded.

**When** Speca checks whether the iteration can finish

**Then**

| Autonomy | Remaining work | Expected result |
| --- | --- | --- |
| Both **Act independently** | No edits | The iteration completes automatically. |
| Both **Act independently** | Valid, conflict-free edits pending | Speca applies the edits to the worktree and completes the iteration automatically. |
| One or both use **Ask first** | No edits | The iteration itself awaits user approval. |

**When** the user approves the pending iteration with no edits

**Then**

- The iteration completes.
- The content of `checkout` and `invoice` stays unchanged.

### Resolve the last conflict in an automatic iteration

**Given**

- `checkout` and `invoice` use **Act independently**. Both refreshes succeeded and their edits passed validation.
- The proposal for `checkout` conflicts with the subtotal in `cart.md`.
- The Refresher used `tax.rate` at `v3` to propose 6% in `invoice.md`. The file now shows 7% on disk.
- While the conflict was open, `tax.rate` advanced to `v4`. Only `invoice` depends on `tax.rate`.
- `receipt` is valid and outdated. Its only blocker is `checkout`.
- All other dependencies are valid and fresh.

**When** the user accepts the proposed subtotal in `cart.md`

**Then**

- The worktree contains the proposed subtotal.
- The iteration stays open for the conflict in `invoice.md`.
- `receipt` waits for the next iteration.

**When** the user keeps the disk version of `invoice.md`

**Then**

- The rate stays at 7%.
- The iteration completes without a separate approval.
- `invoice` is still outdated.

| State of `tax` | Next iteration |
| --- | --- |
| Valid and fresh | Speca refreshes `receipt` and `invoice` together. |
| Valid but outdated | `receipt` starts its refresh. `invoice` waits for `tax` to become fresh. |

### Wait for the last refresh before applying edits

**Given**

- An iteration refreshes `checkout` and `invoice`. Both use **Act independently**. Only `invoice` inherits that setting from its parent, `billing`.
- The proposed rate change from 5% to 6% in `checkout` passes validation and has no conflicts.

**When** the refresh of `checkout` succeeds while `invoice` is still refreshing

**Then**

- The proposal remains pending.
- The rate in the worktree stays at 5%.

**When** the user switches `billing` to **Ask first** while `invoice` is still refreshing

**Then**

- `invoice` inherits **Ask first**.
- `checkout` still uses **Act independently**.

**When** the refresh of `invoice` succeeds without edits

**Then**

- The change to `checkout` awaits user approval.

**When** the user approves the change

**Then**

- The rate in the worktree becomes 6%.
- The iteration completes.

### Approve changes separately

**Given**

- `checkout` and `invoice` have valid, conflict-free edits pending. `checkout` uses **Ask first**.

**When** the user approves only the changes to `checkout`

**Then**

- Only the `checkout` edits appear in the worktree.
- The iteration remains open for `invoice`.

**When** the user requests a revision to `invoice` with feedback

**Then**

- The user can review the revised changes before approval.

**When** the user approves the remaining changes

**Then**

- The worktree includes the revised `invoice` edits.
- The iteration completes.

### Recheck a dependency after the first approval

**Given**

- In one iteration, `checkout` and `invoice` both use **Ask first**. Each refresh proposes a change to its own child.
- The proposal for `checkout` makes `checkout-spec` depend on `invoice-spec`. The proposal for `invoice` adds the reverse reference.
- Each proposal is valid on its own. The files are unchanged on disk.

**When** the user approves the change to `checkout`

**Then**

- `checkout-spec` now depends on `invoice-spec`.

**When** the user tries to approve the change to `invoice`

**Then**

- Speca blocks the reverse reference because it would create a cycle.
- The approved reference remains in the worktree.
- The user can retry the refresh of `invoice` in the same iteration.

### Approve together

**Given**

- The user is reviewing changes to `checkout` and `invoice`. Each proposal is valid on its own. All affected files still match the versions the Refresher read.
- Both entities use **Ask first**.

**When** the user approves all changes at once

**Then**

| Validation of the combined edits | Expected result |
| --- | --- |
| Both proposals pass | The worktree contains both edits. The iteration completes without separate approvals. |
| Validation rejects a cycle because each entity would depend on the other | Neither edit reaches the worktree. The user can inspect the error. The iteration stays open. |
