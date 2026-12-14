# Choosing the default branch

## Sources

- [Default branch](../../product/version-control/repositories.md#default-branch)

## Scenarios

### First visit to an existing repository

**Given**

- The user has `release` checked out in the project directory.

**When** the user opens the repository in Speca for the first time

**Then**

| `origin/HEAD` | Local branches | `init.defaultBranch` | Expected default |
| --- | --- | --- | --- |
| `origin/release` | `main`, `release`, `trunk` | `trunk` | `release` |
| `origin/release` | `main`, `master`, `release` | `master` | `release` |
| Unset | `main`, `release`, `trunk` | `trunk` | `main` |
| Unset | `master`, `release`, `trunk` | `trunk` | `master` |
| Unset | `main`, `master`, `release`, `trunk` | `trunk` | The user is asked to choose. |
| Unset | `release`, `trunk` | `trunk` | `trunk` |
| Unset | `release` | `trunk` | The user is asked to choose. |
| Unset | `release`, `trunk` | Unset | The user is asked to choose. |

### Remember a separate default for each repository

**Given**

- The `billing` and `checkout` repositories each have two local branches, `main` and `master`, and no `origin/HEAD`.
- The user chose `master` for `billing`.

**When** the user opens `checkout` for the first time

**Then**

- Speca asks the user to choose a default branch for `checkout`.

**When** the user reopens each repository after choosing `main` for `checkout` and making no other changes

**Then**

- The user sees no prompt to choose again.

| Repository | Default branch |
| --- | --- |
| `billing` | `master` |
| `checkout` | `main` |
