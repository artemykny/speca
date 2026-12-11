# Creating a branch

## Sources

- [Create a branch](../../product/version-control/branches.md#create-a-branch)

## Scenarios

### Name already in use

**Given**

- The repository has an initial commit and an existing branch named `checkout`.

**When** the user tries to create `checkout`

**Then**

- Speca requires a different name.

**When** the user submits the unused name `checkout-tax`

**Then**

- Speca creates the Git branch `checkout-tax` and its worktree.
