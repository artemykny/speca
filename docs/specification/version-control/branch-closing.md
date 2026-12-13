# Closing a branch

## Sources

- [Closure and deletion](../../product/version-control/branches.md#closure-and-deletion)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)
- [Worktree removal](../../product/version-control/worktrees.md#removal)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Close the current branch

**Given**

- `main` is the default branch. The user is on `checkout` with a clean worktree, `Tax rules` open, and a pending review.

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

### Blocked closure

**Given**

- `main` is the default branch. Propagation is running on `checkout` and an entity refresh is running on `login`.

**When** the user tries to close a branch

**Then**

| Branch | Expected result |
| --- | --- |
| `main` | Speca blocks closure of the default branch. |
| `checkout` | `checkout` stays open and propagation continues. |
| `login` | `login` stays open and the refresh continues. |

### Confirm discarding an edit before switching branches

**Given**

- `main` is the default branch. The user is on `checkout` with a saved `Tax rules` tab and an uncommitted edit to `tax.md`.

**When** the user requests closure of `checkout`

**Then**

- Speca asks the user to confirm discarding the edit.
- `checkout` remains the current branch until the user confirms.
- `Tax rules` remains saved.
- The `checkout` worktree still contains the uncommitted edit to `tax.md`.

**When** the user confirms the discard

**Then**

| Closure | Expected result |
| --- | --- |
| Succeeds | Speca switches to `main` before removing the `checkout` worktree and discarding the edit. |
| Fails | The `checkout` worktree and the edit to `tax.md` remain intact. `Tax rules` remains saved. |
