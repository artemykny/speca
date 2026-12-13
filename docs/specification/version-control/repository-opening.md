# Opening an existing repository

## Sources

- [Initial selection](../../product/version-control/repositories.md#initial-selection)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Worktrees](../../product/version-control/worktrees.md)

## Scenarios

### Initial selection

**Given**

- The default branch is `main`. The `login` feature supports email on `main` and single sign-on on `checkout`.
- The project directory contains an uncommitted edit to `tax.md`.

**When** the user opens the repository in Speca

**Then**

- Speca selects the checked-out branch and leaves it inactive.
- The user can inspect its Git history.
- The edit to `tax.md` remains intact.

| Branch checked out in the project directory | What the user can inspect |
| --- | --- |
| `main` | `login` shows email access and is read-only. |
| `checkout` | `login` shows single sign-on and is read-only. |
