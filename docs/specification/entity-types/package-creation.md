# Creating an entity type package

## Sources

- [Entity type packages](../../product/entity-types/packages.md)
- [Package dependencies](../../product/entity-types/packages.md#package-dependencies)

## Scenarios

### Use a local package immediately

**Given**

- The workspace already contains a local `Writing` package and an installed `Design` package.

**When** the user creates `Product` as an `Entity type package` containing a `Feature` definition

**Then**

- `Feature` is available for new entities in this workspace.
- The local definition can use types from both `Writing` and `Design`.

### Check the minimum package contents

**When** Speca validates a proposed `Product` package

**Then**

| Type definitions | Expected result |
| --- | --- |
| None | The package is invalid. |
| A valid `Feature` definition | The package is valid. |
