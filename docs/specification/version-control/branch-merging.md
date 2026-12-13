# Merging a branch

## Sources

- [Merges](../../product/version-control/branches.md#merges)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)
- [Worktree removal](../../product/version-control/worktrees.md#removal)
- [Agents and reviews](../../product/version-control/branch-context.md#agents-and-reviews)

## Scenarios

### Block merges into or out of a busy branch

**Given**

- Speca is running an entity refresh or propagation on `checkout`.

**When** the user tries to merge `checkout` and `main` in either direction

**Then**

- The merge cannot start while the operation is running.
- The operation on `checkout` continues.

### Apply a committed change

**Given**

- `main` is the default branch. The active branch `checkout` has a committed edit to `tax.md` and a pending review.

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

**When** the user requests a merge of `checkout` into `main`

**Then**

- The `checkout` worktree keeps the 7% edit until the user confirms discarding it.
- A successful merge applies the committed rate of 6% to `main`.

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
