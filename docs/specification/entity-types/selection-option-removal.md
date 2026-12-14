# Removing a selection option

## Sources

- [Selection options](../../product/entity-types/fields.md#selection-options)
- [Entity validity](../../product/entities/validity.md)

## Scenarios

### Remove an option used by one feature

**Given**

- `Feature.status` offers `draft` and `approved`. Both features are valid, with `login` set to `draft` and `checkout` to `approved`.

**When** the user requests removal of `draft`

**Then**

- The user sees a prompt to confirm removal of `draft`.

**When** the user responds to the prompt

**Then**

- `checkout` stays valid with status `approved`.
- `login.status` still displays `draft`.

| Response | Available options | Result for `login` |
| --- | --- | --- |
| Decline | `draft` and `approved` | Valid. |
| Confirm | Only `approved` | Invalid. An error explains that `draft` is no longer available. |

**When** the user changes `login.status` to `approved` after confirming removal

**Then**

- The error clears.
- `login` is valid again.

### Unused option

**Given**

- Every `Feature` has status `approved`.

**When** the user removes the unused option `draft`

**Then**

- `draft` is absent from the options for `Feature.status`.
- The user sees no confirmation prompt.
