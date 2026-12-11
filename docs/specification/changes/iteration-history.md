# Inspecting propagation iterations

## Sources

- [Iteration history](../../product/changes/propagation.md#iteration-history)

## Scenarios

### Follow progress on one branch

**Given**

- The `checkout` branch has one completed iteration, one running iteration, and a pending refresh of `receipt` that depends on `invoice`.

**When** the user inspects the branch’s propagation history

**Then**

| Iteration | Expected information |
| --- | --- |
| Completed or running | Participating entities, refresh results, content revisions, and approvals so far. |
| Upcoming | `receipt` is waiting for `invoice`. |
