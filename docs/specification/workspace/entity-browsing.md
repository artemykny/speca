# Browsing workspace entities

## Sources

- [Entity structure](../../product/entities/structure.md)
- [Entity freshness](../../product/entities/freshness.md)
- [Entity type definition](../../product/entity-types/definition.md)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Inspect a feature and its type

**Given**

- The `features` collection contains `login`, a `Feature` at version `v3`. Its only child is `login-spec`.
- `login` is fresh and its `limitations` field contains `Email only`.

**When** the user opens `login` from the entity tree

**Then**

- The `login` tab shows `Email only` in `limitations`.
- The child list contains only `login-spec`.
- The type is `Feature`.
- The version ID is `v3`.
- The status is fresh.

**When** the user opens `Feature` from the installed entity types

**Then**

- The type definition opens in a tab.
