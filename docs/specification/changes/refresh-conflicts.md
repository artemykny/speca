# Resolving conflicting refresh edits

## Sources

- [Refresh conflicts](../../product/changes/refresh.md#conflicts)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Entity freshness](../../product/entities/freshness.md)

## Scenarios

### Apply an edit while another file has a conflict

**Given**

- The user started a standalone refresh of a fresh `checkout` with **Act independently**. Its brief and dependencies stay current and it has no comments.
- The Refresher proposed adding a subtotal to `cart.md` and changing the rate in `tax.md`. Both edits passed validation.
- Only `tax.md` changed on disk.
- The Refresher read a rate of 5% and proposed 6%. The file on disk now contains 7%.

**When** Speca prepares to apply the proposal

**Then**

- Only `tax.md` shows a conflict. The user can compare the saved rate of 7% with the proposed 6%.
- The worktree copy of `cart.md` already includes the subtotal.
- The rate on disk stays at 7% until the user resolves the conflict.

**When** the user chooses how to resolve the conflict

**Then**

| Choice | Expected result |
| --- | --- |
| Keep the disk version | The rate stays at 7%. `checkout` is fresh, so no further refresh starts. |
| Accept the refresh version | The rate becomes 6%. |

### Refresh an outdated entity using the file the user kept

**Given**

- A standalone refresh of `checkout` used `tax.rate` at `v3` to propose a new example in `cart.md`.
- The user saved a different example in `cart.md`, causing a conflict.
- While the conflict was open, `tax.rate` advanced to `v4`. `checkout` is valid but outdated.

**When** the user keeps the disk version of `cart.md`

**Then**

- The user’s example stays in `cart.md`.
- Speca automatically starts another refresh of `checkout`.
- The Refresher receives the user’s example and `tax.rate` at `v4`.
