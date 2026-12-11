# Removing a selection option

## Sources

- [Field changes](../../product/entity-types/definition.md#field-changes)

## Scenarios

### Option in use

**Given**

- `login.status` is `draft`, one of two options for `Feature.status`.

**When** the user requests removal of `draft`

**Then**

- Speca asks for confirmation.

**When** the user confirms

**Then**

- `login` is invalid.
- Its status still displays `draft` with an error explaining that the option is unavailable.

### Unused option

**Given**

- Every `Feature` has status `approved`.

**When** the user removes the unused option `draft`

**Then**

- Speca removes it without asking for confirmation.
