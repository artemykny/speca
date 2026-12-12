# Editing dependency references

## Sources

- [Entity dependencies](../../product/entities/dependencies.md)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Inspect a new child’s default dependencies

**Given**

- The agent created `login` as a `Feature` under `features` without specifying any dependencies.

**When** the agent lists the dependencies of `login`

**Then**

- The list includes `features` and the `Feature` definition with their recorded version IDs.

### Inspect the definition of `Entity type`

**When** the agent lists dependencies for the definition of `Entity type`

**Then**

- The list omits the definition itself.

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
