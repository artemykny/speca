# Approving a propagation iteration

## Sources

- [Iteration approval](../../product/changes/propagation.md#approval)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Refresh approval](../../product/changes/refresh.md#approval)
- [Refresh conflicts](../../product/changes/refresh.md#conflicts)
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
| Both **Act independently** | All edits applied and conflicts resolved | The iteration completes automatically. |
| Both **Act independently** | An unresolved file conflict | The iteration stays open. |
| One or both use **Ask first** | No edits | The iteration itself awaits user approval. |

**When** the user approves the pending iteration with no edits

**Then**

- The iteration completes.
- The content of `checkout` and `invoice` stays unchanged.

### Wait for the last refresh before applying edits

**Given**

- An iteration refreshes two entities. `checkout` uses **Act independently** and `invoice` uses **Ask first**.
- The proposed rate change from 5% to 6% in `checkout` passes validation and has no conflicts.

**When** the refresh of `checkout` succeeds while `invoice` is still refreshing

**Then**

- The proposal remains pending.
- The rate in the worktree stays at 5%.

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
