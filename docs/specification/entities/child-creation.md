# Creating a child entity

## Sources

- [Children](../../product/entities/structure.md#children)
- [Default operations](../../product/entities/operations.md#default-operations)
- [Migrating a feature directory](../../product/examples.md#migrate-a-feature-directory-to-a-custom-entity)

## Scenarios

### Use a custom type alongside a directory

**Given**

- `features` accepts `Directory` and `Feature` children. It already contains a `login` directory.

**When** the user tries to change the type of `login` to `Feature`

**Then**

- `login` keeps its `Directory` type.

**When** the parent’s agent creates `mobile-login` as a `Feature`

**Then**

- The child list contains both `login` and `mobile-login` with their respective types.
