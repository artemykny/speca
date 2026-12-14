# Resolving conflicting refresh edits

## Sources

- [Refresh conflicts](../../product/changes/refresh.md#conflicts)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Refresh context](../../product/changes/refresh.md#context)
- [Entity freshness](../../product/entities/freshness.md)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Apply an edit while another file has a conflict

**Given**

- The user started a standalone refresh of a fresh `checkout` with **Act independently**. Its brief and dependencies stay current and it has no comments.
- The Refresher proposed adding a subtotal to `cart.md` and changing the rate in `tax.md`. Both edits passed validation.
- Only `tax.md` changed on disk.
- The Refresher read a rate of 5% and proposed 6%. The file on disk now contains 7%.

**When** Speca prepares to apply the proposal

**Then**

- The user sees a conflict only for `tax.md`.
- The worktree copy of `cart.md` already includes the subtotal.
- The rate on disk stays at 7% until the user resolves the conflict.

**When** the user chooses how to resolve the conflict

**Then**

| Choice | Expected result |
| --- | --- |
| Keep the disk version | The rate stays at 7%. `checkout` is fresh, so no further refresh starts. |
| Accept the refresh version | The rate becomes 6%. |
| Merge | The user can view the 7% and 6% versions together while combining them manually or with AI assistance. |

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

### Check the merged text

**Given**

- The brief requires a tax estimate before payment. The dependency `tax-rules` sets the rate at 7%.
- The user requested a rounding example.
- The merged `tax.md` describes a 6% estimate after payment and omits the example.

**When** the user runs the Verify agent

**Then**

- The Verify agent flags the timing of the estimate as inconsistent with the brief.
- It identifies the rate mismatch with `tax-rules`.
- It identifies the missing rounding example.
