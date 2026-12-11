# Browsing workspace entities

## Sources

- [Workspace navigation](../../product/workspace/navigation.md)

## Scenarios

### Inspect a feature and its type

**Given**

- The `features` collection contains the `login` feature at version `v3`. Its only child is `login-spec`.
- `login` is fresh and its `limitations` field contains `Email only`.

**When** the user opens `login` from the entity tree

**Then**

- The tab shows `limitations` and lists `login-spec` as a child.
- The user can inspect the `Feature` type, version `v3`, and fresh status.

**When** the user opens `Feature` from the installed entity types

**Then**

- The type definition opens in a tab.
