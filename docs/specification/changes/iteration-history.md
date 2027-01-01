# Inspecting propagation iterations

## Sources

- [Propagation iterations](../../product/changes/propagation.md#iterations)
- [Refresh approval](../../product/changes/refresh.md#approval)

## Scenarios

### Follow progress on one branch

**Given**

- On the `checkout` branch, iteration 1 updated the rate in `tax` from 5% to 7% with the user’s approval.
- In iteration 2, the first proposal for `invoice` updated the tax rate. The second added a subtotal before tax and awaits approval.
- `receipt` depends on `invoice` and still needs a refresh.

**When** the user inspects the branch’s propagation history

**Then**

| Iteration | What the user can inspect |
| --- | --- |
| Completed | The successful refresh of `tax`, both rates, and the user’s approval. |
| Current | The original `invoice` example, the proposal with the subtotal, and the pending approval. |
| Upcoming | `receipt` is waiting for `invoice`. |

**When** the user inspects the first proposal for `invoice`

**Then**

- The example shows the updated tax rate without the subtotal.
- Only the proposal with the subtotal remains eligible for approval.
