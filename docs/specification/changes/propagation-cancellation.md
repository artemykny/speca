# Canceling propagation

## Sources

- [Cancellation](../../product/changes/propagation.md#cancellation)
- [Iteration approval](../../product/changes/propagation.md#approval)
- [Refresh approval](../../product/changes/refresh.md#approval)

## Scenarios

### Cancel before review starts

**Given**

- An iteration refreshes `checkout` and `invoice`. Both use **Ask first**.
- The refresh of `checkout` succeeded with a proposal to change the rate from 5% to 6%. The proposal is still unavailable for review because `invoice` is refreshing.

**When** the user cancels propagation

**Then**

- The refresh of `invoice` stops.
- The rate in `checkout` stays at 5%.
- Neither entity has a proposal available for approval.

### Cancel after approving one proposal

**Given**

- The user approved a new tax example in `checkout`. The same iteration proposes changing the rate from 5% to 6% in both `invoice` and `refund`.
- `checkout` uses **Ask first**. Both `invoice` and `refund` use **Act independently**.
- The pending proposals pass validation and the files are unchanged on disk.
- The only blocker for `receipt` is its dependency on the outdated `invoice`.

**When** the user cancels propagation

**Then**

- The worktree still contains the new example in `checkout`.
- Both rates remain at 5% on disk.
- The user can review each pending proposal separately.

**When** the user approves only the proposal for `invoice`

**Then**

- The rate in `invoice` becomes 6%.
- `refund` stays at 5% with its proposal still pending.

**When** the user approves the proposal for `refund`

**Then**

- The rate in `refund` becomes 6%.
- No refresh starts for `receipt`.

### Cancel while the Refresher revises a proposal

**Given**

- In the current iteration, `invoice` still awaits review. The user requested a revision to `checkout`.
- The Refresher is adding a rounding example to `checkout` and has yet to finish validation.

**When** the user cancels propagation

**Then**

- The Refresher stops.
- The unfinished example is absent from the worktree.
- Only the proposal for `invoice` remains available for approval.

### Cancel while a dependency blocks progress

**Given**

- Propagation is waiting for the user to set the required field `tax.region`. It is the only blocker for `checkout`.

**When** the user cancels propagation

**Then**

- Propagation stops waiting for `tax.region`.

**When** the user sets `tax.region`

**Then**

- The canceled propagation does not start another iteration.
