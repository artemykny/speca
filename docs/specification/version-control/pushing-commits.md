# Pushing commits to a remote

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Publish a branch update

**Given**

- Local `checkout` is one commit ahead of `origin/checkout`. The user can write to `origin`.

**When** the user pushes `checkout` to `origin` in Speca

**Then**

- The remote `checkout` branch points to the local commit.
