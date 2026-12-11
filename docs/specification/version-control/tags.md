# Tagging a commit

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Keep a release reference

**Given**

- `main` points to the release commit.

**When** the user tags that commit as `v1.0` in Speca

**Then**

- The tag refers to the release commit.

**When** the user adds another commit to `main`

**Then**

- `v1.0` still refers to the release commit.
