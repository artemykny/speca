# Starting a change plan

## Sources

- [Change plan](../../product/changes/plan.md)
- [Plan proposals](../../product/changes/plan.md#proposals)
- [Default branch](../../product/version-control/repositories.md#default-branch)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Choose a branch for planning

**Given**

- `trunk` is the default branch. `billing` is inactive and `checkout` is active.

**When** the user requests a plan to update `tax.md` on the selected branch

**Then**

| Selected branch | Expected result |
| --- | --- |
| `trunk` | The Planner does not start. |
| `billing` | Planning starts. The branch stays inactive. |
| `checkout` | Planning starts on `checkout`. |

### Limit the first proposal to the selected scope

**Given**

- On the active branch `checkout`, updating `cart.md` and `tax.md` also requires a change to their dependency `tax.ts`.

**When** the user opens a new plan

**Then**

- The user can specify which entities to cover and describe the requested change.

**When** the user tries to submit the plan request

**Then**

| Scope | Message | Expected result |
| --- | --- | --- |
| Unspecified | Unspecified | Planning cannot start. |
| Unspecified | `Show tax before payment` | Planning cannot start. |
| `cart.md` and `tax.md` | Unspecified | Planning cannot start. |
| `cart.md` and `tax.md` | `Show tax before payment` | Submission starts the first planning iteration. |

**When** the Planner returns a proposal for the documentation

**Then**

- The Markdown plan summarizes the change.
- It proposes edits to `cart.md` and `tax.md`.
- It flags `tax.ts` as a dependency that needs work without proposing edits to it.

### Select descendants separately

**Given**

- The change affects `checkout`, its child `tax-spec`, and the file `example.md` inside `tax-spec`.

**When** the user submits a plan request with a message describing the change

**Then**

| Selected entities | Entities in the first proposal’s scope |
| --- | --- |
| `checkout` | Only `checkout` |
| `checkout` and `tax-spec` | Both entities, excluding `example.md` |
| `checkout`, `tax-spec`, and `example.md` | All three entities |
