# Approving a refresh

## Sources

- [Refresh approval](../../product/changes/refresh.md#approval)
- [Entity freshness](../../product/entities/freshness.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)
- [Worktrees](../../product/version-control/worktrees.md)
- [Agents and reviews](../../product/version-control/branch-context.md#agents-and-reviews)
- [Iteration approval](../../product/changes/propagation.md#approval)

## Scenarios

### Approve a refresh outside propagation

**Given**

- A change to the brief left `checkout` outdated. Its rate is 5%.
- The user refreshes `checkout` outside propagation. Its brief and dependencies stay current and there are no comments.
- The result passes validation and the worktree still matches the Refresher’s input.

**When** the Refresher reports success

**Then**

| Autonomy of `checkout` | Proposed change | Expected result |
| --- | --- | --- |
| **Act independently** | Set the rate to 6% | Speca automatically writes 6% to the worktree. `checkout` is fresh. |
| **Act independently** | No edits | The refresh completes automatically. `checkout` is fresh at 5%. |
| **Ask first** | Set the rate to 6% | `checkout` remains outdated at 5% pending user approval. |
| **Ask first** | No edits | `checkout` remains outdated until the user approves the result. |

**When** the user approves a pending result

**Then**

- The refresh completes and `checkout` becomes fresh.

| Proposed change | Result in the worktree |
| --- | --- |
| Set the rate to 6% | The rate is 6%. |
| No edits | The rate stays at 5%. |

### Return to a refresh that finished in the background

**Given**

- The active branches `billing` and `checkout` have rates of 5% and 7% respectively in `tax.md`.
- A propagation iteration on `billing` refreshes only `tax.md`, which uses **Ask first**.
- The user switched to `checkout` while the refresh was running.
- The refresh finished with a valid proposal to change the rate to 6%. Both files on disk are unchanged.

**When** the user returns to `billing`

**Then**

- The pending review on `billing` shows the proposed change from 5% to 6%.

**When** the user approves the edit

**Then**

- The rate in the `billing` worktree is 6%.
- The rate in the `checkout` worktree is still 7%.

### Block a cycle

**Given**

- `checkout-tests` depends on `checkout`. A proposed refresh would make `checkout` depend on `checkout-tests`.

**When** validation rejects the proposed dependency during approval

**Then**

- The user can inspect the validation error.
- The dependencies of `checkout` still exclude `checkout-tests`.
