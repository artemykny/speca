# Deleting a branch

## Sources

- [Closure and deletion](../../product/version-control/branches.md#closure-and-deletion)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)
- [Change plan](../../product/changes/plan.md)
- [Canceling propagation](../../product/changes/propagation.md#cancellation)
- [Worktree removal](../../product/version-control/worktrees.md#removal)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Delete the selected branch

**Given**

- `main` is the default branch. The user is on `checkout`, which has a saved `Tax rules` tab and a clean worktree.
- A failed refresh outside propagation awaits a retry on `checkout`. No agent is running.

**When** the user deletes `checkout`

**Then**

- Speca selects `main` before deletion.
- `main` remains inactive.
- Git no longer lists `checkout` as a local branch.
- No saved context remains for `checkout`.

### Protect uncommitted changes

**Given**

- Deleting the non-default branch `checkout` would discard an uncommitted edit to `tax.md`.

**When** the user requests deletion of `checkout`

**Then**

- The user is asked to confirm discarding the edit.
- The worktree and the edit remain intact until the user confirms.

**When** the user responds to the prompt

**Then**

| Response | Expected result |
| --- | --- |
| Decline | Git still lists `checkout`. Its worktree retains the edit to `tax.md`. |
| Confirm | Speca removes the worktree with the edit and deletes the local branch `checkout`. |

### Check for work before deleting a branch

**Given**

- `main` is the default branch. `billing` is inactive. The active branch `checkout` has a clean worktree.

**When** the user tries to delete a branch

**Then**

| Branch | Work on the branch | Expected result |
| --- | --- | --- |
| `main` | None | Git still lists `main` as a local branch. |
| `billing` | The Planner is drafting a plan. | Git still lists `billing`. The branch stays inactive and the Planner continues. |
| `checkout` | The Explorer is answering a question. | Git still lists `checkout` and the Explorer continues. |
| `checkout` | A refresh is running during propagation. | Git still lists `checkout` and the refresh continues in the same iteration. |
| `checkout` | Propagation awaits a retry with no agent running. | Git still lists `checkout` and the same iteration awaits a retry. |
| `checkout` | After cancellation, one proposal awaits individual review and no agent is running. | Git no longer lists `checkout` as a local branch. |
