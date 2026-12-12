# Approving a plan

## Sources

- [Reviewing proposals](../../product/changes/planning.md#reviewing-proposals)
- [Entity and content field deletion](../../product/entities/deletion.md)
- [Removing a type](../../product/entity-types/definition.md#removing-a-type)

## Scenarios

### Feedback still pending

**Given**

- The Planner has returned a ready plan. The user has attached a comment to an unsent response.

**When** the user tries to approve the plan

**Then**

- Approval is unavailable while the feedback remains unsent.

### Detect a change to the second entity

**Given**

- A ready plan changes `login` and `checkout`. All feedback has been sent.
- The proposal uses `checkout` at `v4`, its brief field `intent` at `v2`, and its dependency `tax` at `v3`.
- `login` is unchanged.

**When** the user approves the plan

**Then**

| `checkout` | Brief fields | Dependency | Expected result |
| --- | --- | --- | --- |
| `v4` | `intent` at `v2` | `tax` at `v3` | Both edits appear in the workspace. |
| `v5` | `intent` at `v2` | `tax` at `v3` | A new iteration starts with neither edit applied. |
| `v4` | `intent` at `v3` | `tax` at `v3` | A new iteration starts with neither edit applied. |
| `v4` | `intent` at `v2`, `audience` at `v1` | `tax` at `v3` | A new iteration starts with neither edit applied. |
| `v4` | `intent` at `v2` | `tax` at `v4` | A new iteration starts with neither edit applied. |
| `v4` | `intent` at `v2` | `fees` at `v3` | A new iteration starts with neither edit applied. |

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
| The unused `Feature` type | The user creates `login` as a `Feature`. | A new iteration starts with no edits applied. The type and its new instance remain. |
