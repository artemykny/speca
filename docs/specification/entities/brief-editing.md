# Editing an entity’s brief

## Sources

- [Brief permissions](../../product/entities/brief.md#permissions)
- [Field versions](../../product/entities/versions.md)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Set a child’s scope

**Given**

- The `login` feature contains `login-spec`. The child’s brief has `intent` and `audience` fields.

**When** the agent for `login` sets the child’s `intent` to `Cover expired codes`

**Then**

- Both the parent and child can read the new intent.
- The parent can inspect the new version ID of `intent`.
- The version ID of `audience` stays the same.

**When** the user changes the intent to `Cover expired and reused codes`

**Then**

- `login-spec` now has the revised brief.

**When** the agent for `login-spec` tries to replace its own intent with `Cover expired codes only`

**Then**

- The intent remains `Cover expired and reused codes`.
- Its version ID stays the same.

### Update the root brief

**Given**

- The root brief contains the goal `Document checkout`.

**When** the user adds `Include tax rules` to the root brief

**Then**

- The root agent can read both instructions.

**When** the root agent replaces `tax rules` with `local sales taxes`

**Then**

- The user can read the revised instruction in the root brief.
