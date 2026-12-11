# Renaming a child

## Sources

- [Children](../../product/entities/structure.md#children)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Rename a referenced specification

**Given**

- `login` contains `draft-spec`. A test plan references that child.

**When** the agent for `login` renames `draft-spec` to `login-spec`

**Then**

- The test plan’s reference opens `login-spec`.
- The history still includes revisions made under the old name.
