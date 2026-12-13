# Approving a plan

## Sources

- [Plan approval](../../product/changes/plan.md#approval)
- [Planning iterations](../../product/changes/plan.md#iterations)
- [Plan comments](../../product/changes/plan.md#comments)
- [Entity and content field deletion](../../product/entities/deletion.md)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Removing a type](../../product/entity-types/definition.md#removing-a-type)

## Scenarios

### Check whether approval is available

**When** the user checks whether they can approve the plan

**Then**

| Planner response | Unsent feedback | Approval available |
| --- | --- | --- |
| Questions alone | None | No |
| Draft with questions | None | No |
| Ready plan | A request for revisions | No |
| Ready plan | An attached comment | No |
| Ready plan | None | Yes |

### Detect a change to the second entity

**Given**

- A ready plan changes `login` and `checkout`. All feedback has been sent.
- The proposal uses `checkout` at `v4`, its brief field `intent` at `v2`, and its dependency `tax` at `v3`.
- `login` is unchanged.

**When** the user approves the plan

**Then**

| Change to `checkout` since review | Expected result |
| --- | --- |
| None | Speca applies both edits. |
| Its content advances to `v5` | New planning iteration, neither edit applied. |
| `intent` advances to `v3` | New planning iteration, neither edit applied. |
| `audience` at `v2` replaces `intent` | New planning iteration, neither edit applied. |
| The brief gains an `audience` field | New planning iteration, neither edit applied. |
| The brief loses `intent` | New planning iteration, neither edit applied. |
| `tax` advances to `v4` | New planning iteration, neither edit applied. |
| `fees` at `v3` replaces `tax` | New planning iteration, neither edit applied. |
| The user adds a dependency on `fees` | New planning iteration, neither edit applied. |
| The user removes the dependency on `tax` | New planning iteration, neither edit applied. |

### Recheck a proposed deletion

**Given**

- The plan is ready and all feedback has been sent. The recorded fields, dependencies, and versions still match the workspace.

**When** the user approves the plan

**Then**

| Proposed deletion | Change since review | Expected result |
| --- | --- | --- |
| `checkout` and references to `checkout` and `checkout.legacy` | None | Speca removes the entity and both references without a separate prompt. |
| `checkout.legacy` and its references | None | Speca removes the field and the listed references without a separate prompt. |
| `checkout.legacy` and its references | An out-of-scope file, `tests.md`, now references the field. | A new iteration starts with no edits applied. The field and all references remain. |
| `checkout.legacy` and its references | `tests.md` no longer references the field. | A new iteration starts with no edits applied. The field and remaining references stay intact. |
| The `legacy` field from the `Feature` type | A new `Feature` now has a `legacy` field. | A new iteration starts with no edits applied. Every instance keeps its field. |
| The unused `Feature` type | None | Speca removes the type. |
| The unused `Feature` type | The user creates `login` as a `Feature`. | A new iteration starts with no edits applied. The type and its new instance remain. |
