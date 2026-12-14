# Creating a branch

## Sources

- [Branch creation](../../product/version-control/branches.md#creation)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Worktree preparation](../../product/version-control/worktrees.md#preparation)
- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Start from the selected branch

**Given**

- The user has selected `billing`, two commits ahead of the default branch `main`. The latest commit on `billing` sets the rate in `tax.md` to 5%.
- On `billing`, the user staged a rate of 6%, edited it again to 7%, and created an untracked `notes.md`.

**When** the user creates `checkout`

**Then**

- Git lists `checkout` at the same commit as `billing`.
- While Speca prepares the worktree, `checkout` is inactive and `billing` stays selected.

**When** the `checkout` worktree is ready

**Then**

- `checkout` is active and selected.
- Its worktree is clean, with the rate at 5% and no `notes.md`.
- On `billing`, the staged rate is still 6%, the working copy shows 7%, and `notes.md` remains untracked.

### Branch from an inactive selection

**Given**

- The project directory is on the default branch `main`.
- The user has selected the inactive branch `billing`. Its latest commit adds `invoice.md`, which is absent from `main`.

**When** the user creates `checkout`

**Then**

- Speca selects `checkout` with `invoice.md` in its worktree.
- `billing` remains inactive.
- The project directory stays on `main` without `invoice.md`.

### Recover from a failed first activation

**Given**

- The active branch `billing` is selected. Its latest commit sets the rate in `tax.md` to 5%.
- The user requested a new branch named `checkout`.

**When** worktree preparation fails after Git creates `checkout`

**Then**

- `billing` stays selected.
- The new branch `checkout` is inactive at the same commit as `billing`.

**When** the user commits a rate of 6% on `billing`

**Then**

- `checkout` still points to the commit with the 5% rate.

**When** the user retries activation of `checkout` after fixing the problem

**Then**

- Speca activates and selects the existing `checkout` branch.
- Its worktree shows 5%.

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
