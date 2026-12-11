# Retrieving remote commits

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Inspect an incoming commit before pulling

**Given**

- `main` tracks `origin/main`. The remote has one new commit and the local worktree is clean.

**When** the user fetches from `origin` in Speca

**Then**

- The new commit appears in the history of `origin/main`.
- Local `main` stays at its previous commit.

**When** the user pulls into `main`

**Then**

- Local `main` includes the incoming commit.
