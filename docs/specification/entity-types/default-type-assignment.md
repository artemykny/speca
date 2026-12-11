# Assigning default entity types

## Sources

- [Default entity types](../../product/entity-types/bootstrap.md)

## Scenarios

### Distinguish workspace files from type definitions

**Given**

- A newly configured repository contains a root `brief.md`, a `docs/brief.md` file, and a `Feature` definition under `entity_types/`.

**When** the user inspects the workspace

**Then**

| Item | Expected classification |
| --- | --- |
| `brief.md` | The root brief, excluded from `File` entities. |
| `docs/` | A `Directory`, which is a subtype of `File`. |
| `docs/brief.md` | A `File`. |
| `Feature` under `entity_types/` | An `Entity type` definition. |
