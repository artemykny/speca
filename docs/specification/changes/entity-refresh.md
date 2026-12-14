# Refreshing an entity

## Sources

- [Entity refresh](../../product/changes/refresh.md)
- [Entity validity](../../product/entities/validity.md)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Brief permissions](../../product/entities/brief.md#permissions)
- [Entity freshness](../../product/entities/freshness.md)
- [Entity and field versions](../../product/entities/versions.md)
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

### Check whether a refresh can start

**Given**

- `checkout` references `tax.rate`. The `tax` entity depends on `regions` and requires a `region` field.

**When** the user requests a standalone refresh of `checkout` on the selected branch

**Then**

| Selected branch | State of `checkout` | Dependencies | Expected result |
| --- | --- | --- | --- |
| Default | Valid and outdated | All valid and fresh | The Refresher does not start. |
| Inactive non-default | Valid and outdated | All valid and fresh | The branch stays inactive and the Refresher does not start. |
| Active | Required field unset | All valid and fresh | The Refresher does not start. |
| Active | Invalid reference | `tax.rate` was deleted | The Refresher does not start. |
| Active | Valid and outdated | All valid and fresh | The Refresher starts on the selected branch. |
| Active | Valid and fresh | All valid and fresh | The Refresher starts. |
| Active | Valid and outdated | `tax` is outdated | The Refresher starts. |
| Active | Valid and outdated | `tax` is invalid because `tax.region` is unset. `tax.rate` still resolves. | The Refresher starts. |
| Active | Valid and fresh | `regions` is outdated | The Refresher starts. |
| Active | Valid and fresh | `regions` is invalid | The Refresher starts. |

### Record the versions used during a refresh

**Given**

- The Refresher reads the `intent` brief field of `checkout` at `v2` and its dependencies `tax-rules` at `v5` and `fees.rate` at `v3`.
- `checkout` has no other reference to `fees` and no outstanding comments.

**When** the refresh completes without content edits using the versions it read

**Then**

- The baseline records `intent` at `v2`.
- The dependency list records `tax-rules` at `v5` and `fees.rate` at `v3`.

| Only change between reading and completion | Status of `checkout` |
| --- | --- |
| `intent` advances to `v3` | Outdated |
| `tax-rules` advances to `v6` | Outdated |
| `fees.rate` advances to `v4` | Outdated |
| `fees.owner` changes | Fresh |

**When** the next refresh of an outdated `checkout` completes using the current versions

**Then**

- `checkout` is fresh.
