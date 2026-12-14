# Resolving conflicting refresh edits

## Sources

- [Refresh conflicts](../../product/changes/refresh.md#conflicts)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Apply an edit while another file has a conflict

**Given**

- The user refreshed `checkout` outside propagation with **Act independently**.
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
| Keep the disk version | The rate stays at 7%. |
| Accept the refresh version | The rate becomes 6%. |
| Merge | The user can view the 7% and 6% versions together while combining them manually or with AI assistance. |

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
