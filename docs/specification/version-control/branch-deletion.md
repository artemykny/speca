# Deleting a branch

## Sources

- [Closure and deletion](../../product/version-control/branches.md#closure-and-deletion)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)
- [Worktree removal](../../product/version-control/worktrees.md#removal)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Delete the selected branch

**Given**

- `main` is the default branch. The user is on `checkout`, which has a saved `Tax rules` tab and a clean worktree.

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

### Blocked deletion

**Given**

- `main` is the default branch. Propagation is running on `checkout` and an entity refresh is running on `login`.

**When** the user tries to delete a branch

**Then**

| Branch | Expected result |
| --- | --- |
| `main` | Git still lists `main` as a local branch. |
| `checkout` | Git still lists `checkout` and propagation continues. |
| `login` | Git still lists `login` and the refresh continues. |
