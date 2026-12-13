# Inspecting propagation iterations

## Sources

- [Propagation iterations](../../product/changes/propagation.md#iterations)

## Scenarios

### Follow progress on one branch

**Given**

- On the `checkout` branch, iteration 1 updated the rate in `tax` from 5% to 7% with the user’s approval.
- In iteration 2, the refresh of `invoice` succeeded. Its revised tax example awaits approval.
- `receipt` depends on `invoice` and still needs a refresh.

**When** the user inspects the branch’s propagation history

**Then**

| Iteration | What the user can inspect |
| --- | --- |
| Completed | The successful refresh of `tax`, both rates, and the user’s approval. |
| Current | The successful refresh of `invoice`, its original and proposed examples, and the pending approval. |
| Upcoming | `receipt` is waiting for `invoice`. |
