# Reviewing earlier plan iterations

## Sources

- [Plan history](../../product/changes/planning.md#plan-history)
- [Reviewing proposals](../../product/changes/planning.md#reviewing-proposals)

## Scenarios

### Revisit feedback

**Given**

- Iteration 1 includes a question about tax and a submitted answer with an attached comment. Iteration 2 is current.

**When** the user opens iteration 1

**Then**

- The user can read its plan, proposed file content, question, answer, and comment.
- The earlier iteration is read-only.

**When** the user returns to iteration 2

**Then**

- The user can respond to the current proposal.
- The comment from iteration 1 is absent.

### Review a completed plan

**Given**

- The user has completed a plan with two iterations.

**When** the user opens the plan in the temporary local archive

**Then**

- Both iterations remain available for review.
