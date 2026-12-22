# Change propagation

Users can propagate direct edits, changes from an approved plan, or version changes to [external entities](../entities/external-entities.md). Propagation brings affected entities up to date in dependency order.

## Eligibility

During propagation, only [outdated](../entities/freshness.md) workspace entities are eligible for [refresh](refresh.md).

An eligible entity is ready for an iteration when it is [valid](../entities/validity.md) and all its direct and indirect workspace dependencies are valid and fresh. Users can see which entities are ready before starting propagation.

## Iterations

Each iteration refreshes every affected entity ready at its start. Speca automatically starts the next iteration if any entities are ready when the current one ends. Propagation finishes when all affected entities are fresh and all edits requested in comments are complete.

Refreshes within an iteration are independent. If one fails, Speca preserves the others’ pending edits and any changes already applied to the worktree. [Retrying the refresh](refresh.md#retries) continues the same propagation iteration. If a problem blocks propagation, the agent explains what the user must resolve to resume it.

Users can inspect the entities, refresh results, content revisions, and approvals for current and completed iterations on a branch. For upcoming iterations, Speca shows which dependencies each entity is waiting for.

## Approval

Once all refreshes succeed, Speca checks the [agent autonomy](../entities/agent-autonomy.md) of every entity in the iteration, including those that needed no edits.

- If all entities use **Act independently**, the iteration completes automatically once all [conflicts](refresh.md#conflicts) are resolved and Speca applies any pending edits.
- If any entity uses **Ask first**, the user can request revisions with feedback or [approve edits](refresh.md#approval) one entity at a time or all at once. The iteration completes once the user approves all changes. If there are no changes, the user approves the iteration itself.

## Cancellation

When the user cancels propagation, Speca stops its running refreshes and starts no further iterations. Edits already applied to the worktree stay in place. Speca keeps only the proposals already awaiting review so the user can approve them individually.
