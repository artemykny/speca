# Discovering external entities

## Sources

- [Discovery and persistence](../../product/entities/external-entities.md#discovery-and-persistence)
- [Entity freshness](../../product/entities/freshness.md)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)

## Scenarios

### Identify the same external entity from two references

**Given**

- Workspace entities `A` and `B` have the same type. Both use the same external entity `X` at `v1`.

**When** Speca resolves the dependencies of `A` and `B` for the first time

**Then**

- The integration for their entity type returns the same entity ID for both references.
- Each reference records `v1`.
- Speca creates no workspace entity for `X`.

### Resolve a saved reference after a restart

**Given**

- When Speca closed, workspace entity `A` was fresh and depended on external entity `X` at `v1`.
- The local cache still contains `v1`. Nothing in the workspace has changed.

**When** the user reopens the workspace

**Then**

- The saved reference in `A` retains the ID of `X` and the recorded version `v1`.

| Result from the entity type integration | Expected result for `A` |
| --- | --- |
| `X` is still at `v1` | Fresh |
| `X` has advanced to `v2` | Outdated |
| The integration cannot resolve `X` | Invalid because the reference is unresolved. |
