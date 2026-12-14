# Merging a branch

## Sources

- [Merges](../../product/version-control/branches.md#merges)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)
- [Change plan](../../product/changes/plan.md)
- [Propagation iterations](../../product/changes/propagation.md#iterations)
- [Refresh conflicts](../../product/changes/refresh.md#conflicts)
- [Worktree removal](../../product/version-control/worktrees.md#removal)
- [Agents and reviews](../../product/version-control/branch-context.md#agents-and-reviews)

## Scenarios

### Block merges into or out of a busy branch

**Given**

- `main` is the default branch and has no work in progress.

**When** the user tries to merge `checkout` and `main` in either direction

**Then**

- The merge does not start.

| Branch status | Work on `checkout` | State after the attempt |
| --- | --- | --- |
| Inactive | The Planner is drafting a plan. | Planning continues and the branch stays inactive. |
| Active | The Refresher is updating `tax` outside propagation. | The refresh continues. |
| Active | The Verify agent is checking a resolution to a refresh conflict. | Verification continues. |
| Active | Propagation is refreshing `tax`. | Propagation continues. |
| Active | Propagation awaits approval of edits with no agent running. | The same edits await approval. |
| Active | Propagation awaits conflict resolution with no agent running. | The conflict remains open in the same iteration. |
| Active | Propagation awaits a retry with no agent running. | The same failed refresh is available to retry. |
| Active | Propagation cannot continue until the user fills in `tax.region`. No agent is running. | Propagation still awaits the missing value. |

### Apply a committed change

**Given**

- `main` is the default branch. The active branch `checkout` has a committed edit to `tax.md` and a plan awaiting review.
- A standalone refresh on `checkout` failed and awaits a retry. No agent is running.

**When** the user merges `checkout` into `main`

**Then**

- `main` remains inactive.

| Outcome | Expected state |
| --- | --- |
| Merge fails | The `checkout` worktree still exists and the review remains pending. |
| Merge and worktree removal succeed | `main` contains the edit. The review is no longer pending. `checkout` is inactive and available for reactivation. |
| Merge succeeds but worktree removal fails | `main` contains the edit. `checkout` stays active with its review pending. The user can retry removal without repeating the merge. |

**When** Speca removes the `checkout` worktree on retry

**Then**

- The history of `main` is unchanged by the retry.
- `checkout` becomes inactive.
- Its review is no longer pending.

### Protect uncommitted edits on the source branch

**Given**

- The active, non-default branch `checkout` has a committed rate of 6% in `tax.md` and an uncommitted edit to 7%.
- The rate on `main` is 5%. The branches can merge without conflicts.

**When** the user requests a merge of `checkout` into `main`

**Then**

- Speca asks the user to confirm discarding the 7% edit before starting the merge.

**When** the user declines

**Then**

- Speca cancels the merge.
- The history of `main` is unchanged and its rate is still 5%.
- `checkout` stays active with the uncommitted 7% edit intact.

**When** the user retries the merge

**Then**

| How the user handles the edit | Expected result |
| --- | --- |
| Commit the edit on `checkout` before retrying | `main` includes the new commit and shows 7%. |
| Remove the edit from `checkout` before retrying | `main` shows 6%. No discard prompt appears. |
| Confirm the discard when Speca asks again | `main` shows 6%. Speca discards the 7% edit when removing the source worktree. |

### Merge the default branch into a feature branch

**Given**

- The default branch `main` has a committed edit to `tax.md` and a pending review of changes to `login`.
- The `Tax rules` tab is open on `main`.

**When** the user merges `main` into `checkout`

**Then**

- `checkout` contains the edit to `tax.md`.
- `main` remains inactive.
- The `Tax rules` tab stays open on `main`.
- The user can still review the changes to `login` on `main`.
