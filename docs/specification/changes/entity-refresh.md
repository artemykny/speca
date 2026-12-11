# Refreshing an entity

## Sources

- [Entity refresh](../../product/changes/entity-refresh.md)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Update a feature and its children

**Given**

- `checkout` is a valid `Feature` under `features`. Its brief and a comment request an example for local tax.
- It depends on `tax-rules` and contains `tax-spec` and `legacy-spec`.

**When** the Refresher starts work on `checkout`

**Then**

- The agent receives the `Feature` definition, type instructions, and generic instructions.
- It can inspect `features`, the brief, the comment, `tax-rules`, and all current content of `checkout`.
- It can inspect both children’s briefs and dependencies.

**When** the agent prepares the revised feature

**Then**

- The proposal can update the tax example, revise the brief and dependencies of `tax-spec`, remove `legacy-spec`, and create `tax-tests`.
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

**When** the refresh completes using `v5`

**Then**

- Speca records `v5` for `tax-rules` on `checkout`.
- `checkout` is still outdated.
