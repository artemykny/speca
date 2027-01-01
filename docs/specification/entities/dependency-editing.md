# Editing dependency references

## Sources

- [Entity dependencies](../../product/entities/dependencies.md)
- [Field types](../../product/entity-types/fields.md#field-types-in-the-ui)
- [Default operations](../../product/entities/operations.md#default-operations)
- [Entity validity](../../product/entities/validity.md)
- [Entity freshness](../../product/entities/freshness.md)

## Scenarios

### Inspect a new child’s default dependencies

**Given**

- The agent created `login` as a `Feature` under `features` without specifying any dependencies.

**When** the agent lists the dependencies of `login`

**Then**

- The list includes `features` and the `Feature` definition with their recorded version IDs.

### Set a field to reference another entity

**Given**

- The `login` feature has a `market` field of type `Region`.
- `login` has no dependency on the `Europe` region.

**When** the user sets `login.market` to `Europe`

**Then**

- `login.market` references `Europe`.
- The dependency list for `login` remains unchanged.

### Inspect the definition of `Entity type`

**When** the agent lists dependencies for the definition of `Entity type`

**Then**

- The list omits the definition itself.

### Trace the root’s type dependency

**Given**

- The workspace root uses `Project`, defined in the `Product` package.
- The package depends on the workspace root through its parent.

**When** the user follows the root’s dependencies

**Then**

- The root depends on the `Project` definition.
- The definition has no parent dependency on `Product`.
- No dependency path from the definition leads back to the root.

### Change which content a child uses

**Given**

- `tests` contains `sign-in-tests`. The `limitations` field on a separate feature `login` is at `v3`.

**When** the agent for `tests` adds a reference from `sign-in-tests` to `login.limitations`

**Then**

- The child’s dependency list records `v3` for `login.limitations`.
- The child’s agent can open the referenced field.

**When** the child’s agent removes that reference

**Then**

- `login.limitations` is absent from the child’s dependency list.

**When** the child’s agent adds a reference to the whole `login` entity

**Then**

- The reference records the version ID of `login`.
- The child’s agent can open `login` through the reference.

**When** the agent for `tests` removes the reference to `login`

**Then**

- The child’s dependency list no longer includes `login`.

### Repair an unresolved reference

**Given**

- `tests` contains `sign-in-tests`, whose last completed refresh used `login.limitations`.
- The user kept that reference when deleting the field. It is the only reason `sign-in-tests` is invalid.

**When** the agent for `tests` removes the unresolved reference from `sign-in-tests`

**Then**

- `sign-in-tests` is valid again.
- It is outdated because the last refresh used `login.limitations`.
