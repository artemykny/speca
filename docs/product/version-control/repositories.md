# Repositories

## Default branch

For an existing [workspace repository](../workspace/configuration.md#repository-settings), Speca uses the first matching rule.

1. If `origin/HEAD` identifies a branch, use that branch.
2. If exactly one of `main` and `master` exists locally, use it.
3. If neither exists locally and `init.defaultBranch` names an existing local branch, use that branch.
4. Otherwise, ask the user to choose a branch and remember the choice for this repository.

## Initial selection

When the user opens an existing repository, Speca selects the branch checked out in the project directory. That branch remains [inactive](branches.md#activation).
