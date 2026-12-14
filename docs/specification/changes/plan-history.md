# Reviewing earlier plan iterations

## Sources

- [Planning iterations](../../product/changes/plan.md#iterations)
- [Plan comments](../../product/changes/plan.md#comments)
- [Branch merges](../../product/version-control/branches.md#merges)

## Scenarios

### Revisit feedback

**Given**

- In iteration 1, the user submitted an answer about tax with comments on the plan and the proposed edit to `tax.md`. Iteration 2 is current.

**When** the user opens iteration 1

**Then**

- The user can read the plan, proposed file content, question, and submitted answer with both comments.
- Each comment appears on its original selection.
- The earlier iteration is read-only.

**When** the user returns to iteration 2

**Then**

- The user can continue reviewing and responding to the current proposal.
- Neither comment from iteration 1 appears.

### Keep a completed plan until it expires

**Given**

- The user completed a plan with two iterations on `checkout` and committed the edits.

**When** the user merges `checkout` into `main` one day after completing the plan

**Then**

- Both iterations remain available in the local archive.

**When** the user restarts Speca 29 days after completing the plan

**Then**

- The user can still review both iterations.

**When** 30 days have elapsed since the plan was completed

**Then**

- The plan is no longer available in the local archive.
