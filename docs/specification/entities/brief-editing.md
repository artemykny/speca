# Editing an entity’s brief

## Sources

- [Brief](../../product/entities/structure.md#brief)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Set a child’s scope

**Given**

- The `login` feature contains `login-spec`. The child’s brief has an `intent` field.

**When** the agent for `login` sets the child’s `intent` to `Cover expired codes`

**Then**

- Both the parent and child can read the new intent.
- The parent can inspect the new version ID of the field.

**When** the user changes the intent to `Cover expired and reused codes`

**Then**

- `login-spec` now has the revised brief.

### Update the root brief

**Given**

- The workspace brief contains the goal `Document checkout`.

**When** the user adds `Include tax rules` to the root brief

**Then**

- The root agent can read both instructions.

**When** the root agent replaces `tax rules` with `local sales taxes`

**Then**

- The user can read the revised instruction in the root brief.
