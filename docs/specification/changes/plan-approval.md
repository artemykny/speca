# Approving a plan

## Sources

- [Reviewing proposals](../../product/changes/planning.md#reviewing-proposals)
- [Deleting an entity or content field](../../product/entities/dependencies.md#deleting-an-entity-or-content-field)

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

### Confirm a proposed deletion

**Given**

- The plan is ready, has no unsent feedback, and still matches the workspace. It proposes deleting `checkout.legacy` and removing its references.

**When** the user approves the plan

**Then**

- `checkout` no longer has a `legacy` field.
- All references listed for removal are gone.
- The user sees no separate deletion prompt.
