# Refreshing an entity

## Sources

- [Entity refresh](../../product/changes/refresh.md)
- [Brief permissions](../../product/entities/brief.md#permissions)
- [Entity freshness](../../product/entities/freshness.md)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Update a feature and its children

**Given**

- `checkout` is a valid `Feature` under `features`. Its brief requests a local tax example.
- It depends on `tax-rules` and contains `tax-spec` and `legacy-spec`.
- A comment asks the Refresher to revise the brief and dependencies of `tax-spec` and replace `legacy-spec` with `tax-tests`.

**When** the Refresher starts work on `checkout`

**Then**

- The agent receives the `Feature` definition, type instructions, and generic instructions.
- It can inspect `features`, the brief, the comment, `tax-rules`, and all current content of `checkout`.
- It can inspect `tax-spec` and `legacy-spec`, including each child’s brief and dependencies.

**When** the agent prepares the revised feature

**Then**

- The proposed content includes a local tax example.
- The proposal revises the brief of `tax-spec`.
- It updates the dependencies of `tax-spec`.
- It lists `legacy-spec` for deletion.
- It includes a new child, `tax-tests`.
- The agent can validate these edits.

### Reject an invalid entity

**Given**

- `checkout` has an unset field that makes it invalid.

**When** the user requests a refresh of `checkout`

**Then**

- The Refresher does not start on `checkout`.

### Dependency advances during refresh

**Given**

- While refreshing `checkout`, the Refresher reads `tax-rules` at `v5`. The dependency advances to `v6` before the agent finishes.
- The brief and all other dependencies stay current. There are no unaddressed comments.

**When** the refresh completes using `v5`

**Then**

- The dependency list for `checkout` shows `v5` as the recorded version of `tax-rules`.
- `checkout` is still outdated.

**When** the next refresh completes using the current version `v6`

**Then**

- `checkout` is fresh.
