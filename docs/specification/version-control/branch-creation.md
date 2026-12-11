# Creating a branch

## Sources

- [Create a branch](../../product/version-control/branches.md#create-a-branch)

## Scenarios

### Name already in use

**Given**

- The repository has an initial commit and an existing branch named `checkout`.

**When** the user tries to create `checkout`

**Then**

- Git lists no new branch.
- The user must choose a different name to proceed.

**When** the user submits the unused name `checkout-tax`

**Then**

- Git lists a new branch named `checkout-tax`.
- `checkout-tax` has its own worktree.
