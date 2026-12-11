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
| `main` | `main` is selected and active. Its worktree is the project directory. |
| `checkout` | `checkout` is selected and inactive. |
