# Adding a field to a type

## Sources

- [Field changes](../../product/entity-types/definition.md#field-changes)

## Scenarios

### Leave an optional field empty

**Given**

- `login` and `checkout` are valid `Feature` entities.

**When** the user adds an optional `reviewer` field to `Feature`

**Then**

- `reviewer` is unset on both entities.
- Both entities are invalid.

**When** the user sets `login.reviewer` to `null`

**Then**

- `login` is valid.
- `checkout` remains invalid.

**When** the user explicitly marks `checkout.reviewer` empty

**Then**

- `checkout` is valid.
