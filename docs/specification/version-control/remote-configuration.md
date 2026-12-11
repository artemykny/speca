# Configuring a Git remote

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Add a second remote

**Given**

- The project has an `origin` remote. The user has access to a second Git repository.

**When** the user adds the second repository as `upstream` in Speca

**Then**

- The project has separate `origin` and `upstream` remotes pointing to their respective repositories.
