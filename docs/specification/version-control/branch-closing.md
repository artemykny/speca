# Closing a branch

## Sources

- [Closure and deletion](../../product/version-control/branches.md#closure-and-deletion)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)
- [Propagation iterations](../../product/changes/propagation.md#iterations)
- [Worktree removal](../../product/version-control/worktrees.md#removal)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Close the current branch

**Given**

- `main` is the default branch. The user is on `checkout` with a clean worktree and `Tax rules` open.
- A refresh outside propagation awaits review on `checkout`. No agent is running.

**When** the user closes `checkout`

**Then**

- Speca selects `main` before removing the `checkout` worktree.
- `main` remains inactive.
- Git no longer lists a worktree for `checkout`.
- Git still lists `checkout` as a branch.
- `checkout` is inactive.
- `checkout` has no saved tabs.
- The review is no longer pending.

**When** the user reactivates `checkout`

**Then**

- `Tax rules` does not reopen.

### Check for work before closing a branch

**Given**

- `main` is the default branch. The active branch `checkout` has a clean worktree.

**When** the user tries to close a branch

**Then**

| Branch | Work on the branch | Expected result |
| --- | --- | --- |
| `main` | None | Speca blocks closure of the default branch. |
| `checkout` | The Planner is drafting a plan. | `checkout` stays active and planning continues. |
| `checkout` | The Refresher is updating `tax`. | `checkout` stays active and the refresh continues. |
| `checkout` | Propagation awaits approval with no agent running. | `checkout` stays active and the iteration still awaits approval. |
| `checkout` | Propagation has finished and no agent is running. | Speca closes `checkout`. |

### Confirm discarding an edit before switching branches

**Given**

- `main` is the default branch. The user is on `checkout` with a saved `Tax rules` tab and an uncommitted edit to `tax.md`.

**When** the user requests closure of `checkout`

**Then**

- Speca asks the user to confirm discarding the edit.
- `checkout` remains the current branch until the user confirms.
- `Tax rules` remains saved.
- The `checkout` worktree still contains the uncommitted edit to `tax.md`.

**When** the user responds to the discard prompt

**Then**

| Response | Closure | Expected result |
| --- | --- | --- |
| Decline | Canceled | `checkout` stays active and selected. Its worktree retains the edit to `tax.md` and `Tax rules` remains saved. |
| Confirm | Succeeds | Speca switches to `main` before removing the `checkout` worktree and discarding the edit. |
| Confirm | Fails | The `checkout` worktree and the edit to `tax.md` remain intact. `Tax rules` remains saved. |
