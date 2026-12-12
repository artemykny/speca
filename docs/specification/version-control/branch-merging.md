# Merging a branch

## Sources

- [Branches](../../product/version-control/branches.md)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Wait for work on the source branch

**Given**

- Speca is running either an entity refresh or propagation on `checkout`.

**When** the user tries to merge `checkout` into `main`

**Then**

- The merge cannot start until that operation stops.

### Apply a committed change

**Given**

- `checkout` is an active, non-default branch with a committed edit to `tax.md` and a pending review.

**When** the user merges `checkout` into `main`

**Then**

| Outcome | Expected state |
| --- | --- |
| Merge fails | The `checkout` worktree still exists and the review remains pending. |
| Merge and worktree removal succeed | `main` contains the edit. The review is no longer pending. `checkout` is inactive and available for reactivation. |
| Merge succeeds but worktree removal fails | `main` contains the edit. `checkout` stays active with its review pending. The user can retry removal without repeating the merge. |

**When** Speca removes the `checkout` worktree on retry

**Then**

- `checkout` becomes inactive.
- Its review is no longer pending.

### Merge the default branch into a feature branch

**Given**

- The default branch `main` has a committed edit to `tax.md` and a pending review of changes to `login`.
- The `Tax rules` tab is open on `main`.

**When** the user merges `main` into `checkout`

**Then**

- `checkout` contains the edit to `tax.md`.
- `main` stays active.
- The `Tax rules` tab stays open on `main`.
- The user can still review the changes to `login` on `main`.
