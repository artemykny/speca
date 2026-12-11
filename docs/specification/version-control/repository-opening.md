# Opening an existing repository

## Sources

- [Branches](../../product/version-control/branches.md)

## Scenarios

### Initial selection

**Given**

- The default branch is `main`. The repository also contains `checkout`.

**When** the user opens the repository in Speca

**Then**

| Branch checked out in the project directory | Expected selection |
| --- | --- |
| `main` | Speca selects `main`. It is active and uses the project directory as its worktree. |
| `checkout` | `checkout` is selected and inactive. |
