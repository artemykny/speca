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

- Speca switches to `main` before deleting the Git branch.
- Speca removes the saved context for `checkout`.

### Protect uncommitted changes

**Given**

- The non-default branch `checkout` has an uncommitted edit to `tax.md`.

**When** deleting `checkout` would discard the edit

**Then**

- Speca requires explicit confirmation before removing the worktree.

### Protect the default branch

**Given**

- `main` is the default branch.

**When** the user tries to delete `main`

**Then**

- Speca prevents deletion.
