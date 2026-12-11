# Choosing the default branch

## Sources

- [Branches](../../product/version-control/branches.md)

## Scenarios

### First visit to an existing repository

**Given**

- The user has `release` checked out in the project directory.

**When** the user opens the repository in Speca for the first time

**Then**

| `origin/HEAD` | Local branches | `init.defaultBranch` | Expected default |
| --- | --- | --- | --- |
| `origin/release` | `main`, `release`, `trunk` | `trunk` | `release` |
| Unset | `main`, `release`, `trunk` | `trunk` | `main` |
| Unset | `master`, `release`, `trunk` | `trunk` | `master` |
| Unset | `main`, `master`, `release`, `trunk` | `trunk` | Ask the user |
| Unset | `release`, `trunk` | `trunk` | `trunk` |
| Unset | `release` | `trunk` | Ask the user |
| Unset | `release`, `trunk` | Unset | Ask the user |

### Remember the user's choice

**Given**

- The repository has two local branches, `main` and `master`, and no `origin/HEAD`.
- The user chose `master` when Speca asked for a default branch.
- The repository's branches and settings have stayed the same.

**When** the user reopens the repository

**Then**

- Speca uses `master` as the default branch.
- Speca does not ask the user to choose again.
