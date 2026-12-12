# Removing a selection option

## Sources

- [Selection options](../../product/entity-types/fields.md#selection-options)

## Scenarios

### Option in use

**Given**

- `login.status` is `draft`, one of two options for `Feature.status`.

**When** the user requests removal of `draft`

**Then**

- The user sees a prompt to confirm removal of `draft`.

**When** the user confirms

**Then**

- `draft` is no longer an option for `Feature.status`.
- `login` is invalid.
- `login.status` still displays `draft`.
- An error explains that the option is unavailable.

### Unused option

**Given**

- Every `Feature` has status `approved`.

**When** the user removes the unused option `draft`

**Then**

- `draft` is absent from the options for `Feature.status`.
- The user sees no confirmation prompt.
