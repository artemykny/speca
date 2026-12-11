# Creating an entity type package

## Sources

- [Creating entity type packages](../../product/entity-types/creation.md)
- [Package dependencies](../../product/entity-types/installation.md#package-dependencies)

## Scenarios

### Use a local package immediately

**Given**

- The workspace already contains a local `Writing` package and an installed `Design` package.

**When** the user creates `Product` as an `Entity type package` containing a `Feature` definition

**Then**

- `Feature` is available for new entities in this workspace.
- The local definition can use types from both `Writing` and `Design`.
