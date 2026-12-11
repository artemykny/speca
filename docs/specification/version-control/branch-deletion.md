# Deleting a branch

## Sources

- [Close or delete a branch](../../product/version-control/branches.md#close-or-delete-a-branch)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Delete the selected branch

**Given**

- `main` is the default branch. The user is on `checkout`, which has a saved `Tax rules` tab and a clean worktree.

**When** the user deletes `checkout`

**Then**

- `main` becomes the current branch before deletion.
- Git no longer lists `checkout` as a local branch.
- No saved context remains for `checkout`.

### Protect uncommitted changes

**Given**

- Deleting the non-default branch `checkout` would discard an uncommitted edit to `tax.md`.

**When** the user requests deletion of `checkout`

**Then**

- The user is asked to confirm discarding the edit.
- The worktree and the edit remain intact until the user confirms.

### Protect the default branch

**Given**

- `main` is the default branch.

**When** the user tries to delete `main`

**Then**

- Git still lists `main` as a local branch.
