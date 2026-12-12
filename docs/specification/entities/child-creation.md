# Creating a child entity

## Sources

- [Identity and metadata](../../product/entities/structure.md#identity-and-metadata)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Use a custom type alongside a directory

**Given**

- `features` accepts `Directory` and `Feature` children. It already contains a `login` directory.

**When** the agent for `features` creates `mobile-login` as a `Feature`

**Then**

- `features` lists both `login` and `mobile-login` as children.
- Inspecting `mobile-login` reports its type as `Feature`.

**When** the user tries to change the type of `mobile-login` to `Directory`

**Then**

- Inspecting `mobile-login` still reports `Feature`.
