# Reviewing earlier plan iterations

## Sources

- [Planning iterations](../../product/changes/plan.md#iterations)
- [Plan comments](../../product/changes/plan.md#comments)

## Scenarios

### Revisit feedback

**Given**

- In iteration 1, the user detached one comment and submitted an answer about tax with a second comment attached. Iteration 2 is current.

**When** the user opens iteration 1

**Then**

- The user can read its plan, proposed file content, question, and submitted answer with its attachment.
- The detached comment is still on the plan.
- The earlier iteration is read-only.

**When** the user returns to iteration 2

**Then**

- The user can continue reviewing and responding to the current proposal.
- Neither comment from iteration 1 appears.

### Review a completed plan

**Given**

- The user has completed a plan with two iterations.

**When** the user opens the plan in the temporary local archive

**Then**

- Both iterations remain available for review.
