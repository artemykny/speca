# Starting a change plan

## Sources

- [Change planning](../../product/changes/planning.md)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Limit the first proposal to the selected scope

**Given**

- The `checkout` documentation spans `cart.md` and `tax.md`. Updating both also requires a change to `tax.ts` outside the documentation.

**When** the user submits the documentation as the scope and `Show tax before payment` as the message

**Then**

- The first planning iteration is in progress.

**When** the Planner returns a proposal

**Then**

- The Markdown plan summarizes the change.
- It proposes edits to `cart.md` and `tax.md`.
- It flags `tax.ts` as a dependency that needs work without proposing edits to it.
