# Starting a change plan

## Sources

- [Change plan](../../product/changes/plan.md)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Limit the first proposal to the selected scope

**Given**

- The `checkout` documentation spans `cart.md` and `tax.md`. Updating both also requires a change to `tax.ts` outside the documentation.

**When** the user opens a new plan

**Then**

- The user can specify which entities to cover and describe the requested change.

**When** the user tries to submit the plan request

**Then**

| Scope | Message | Expected result |
| --- | --- | --- |
| Unspecified | Unspecified | Planning cannot start. |
| Unspecified | `Show tax before payment` | Planning cannot start. |
| Documentation | Unspecified | Planning cannot start. |
| Documentation | `Show tax before payment` | Submission starts the first planning iteration. |

**When** the Planner returns a proposal for the documentation

**Then**

- The Markdown plan summarizes the change.
- It proposes edits to `cart.md` and `tax.md`.
- It flags `tax.ts` as a dependency that needs work without proposing edits to it.
