# Removing an entity type

## Sources

- [Removing a type](../../product/entity-types/definition.md#removing-a-type)

## Scenarios

### One remaining instance

**Given**

- `login` is the only remaining entity of type `Feature`.

**When** the user tries to delete `Feature`

**Then**

- The `Feature` definition still exists.
- `login` retains its type.
