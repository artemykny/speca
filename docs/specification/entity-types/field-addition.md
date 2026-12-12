# Adding a field to a type

## Sources

- [Entity type definition](../../product/entity-types/definition.md)
- [Field changes](../../product/entity-types/fields.md#field-changes)

## Scenarios

### Set a required field while an optional field is unset

**Given**

- The user defined `Feature` in the UI with the following fields and children.
  - **Brief fields** — `intent`, a text field describing what the feature should cover.
  - **Content fields** — `limitations`, a text field describing the feature’s constraints.
  - **Children** — a `specs` collection of `Spec` entities.
- `login` is a valid `Feature` with `limitations` set to `SSO only`.

**When** the user adds a required `owner` field and an optional `notes` field to the content of `Feature`

**Then**

- Both `login.owner` and `login.notes` are unset.
- `login` is invalid.

**When** the user sets `login.owner` to `Identity team`

**Then**

- `login` remains invalid because `login.notes` is still unset.
- `login.limitations` still contains `SSO only`.

**When** the user sets `login.notes` to `null`

**Then**

- `login` is valid.
- `login.owner` still contains `Identity team`.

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
