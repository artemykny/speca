# Assigning default entity types

## Sources

- [Default entity types](../../product/entity-types/default-types.md)
- [Repository settings](../../product/workspace/configuration.md#repository-settings)

## Scenarios

### Distinguish workspace files from type definitions

**Given**

- A newly configured repository contains a root `brief.md` and a `docs/brief.md` file. The `entity_types/` directory contains a `Feature` definition and a `product/` subdirectory.

**When** the user inspects the workspace

**Then**

| Item | Expected classification |
| --- | --- |
| `brief.md` | The root brief, excluded from `File` entities. |
| `docs/` | A `Directory`, which is a subtype of `File`. |
| `docs/brief.md` | A `File`. |
| `entity_types/` and `entity_types/product/` | Both excluded from `Directory` entities. |
| `Feature` under `entity_types/` | An `Entity type` definition, excluded from `File` entities. |
