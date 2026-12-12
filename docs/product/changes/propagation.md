# Change propagation

Propagation brings affected entities up to date in dependency order. An entity is eligible for [refresh](entity-refresh.md) when its parent, brief, or dependencies change or when it has a comment to address.

## Running an iteration

In each iteration, Speca refreshes every affected entity that qualifies for [refresh](entity-refresh.md) and whose direct and indirect dependencies are all [valid](../entities/structure.md#entity-structure) and [fresh](../entities/dependencies.md#freshness) at the start of the iteration. The user can see which entities are ready before starting propagation.

Refreshes within an iteration are independent. If one fails, Speca preserves the other refreshes’ pending edits and any edits already applied to the worktree. [Retrying the failed refresh](entity-refresh.md#retrying-a-refresh) continues the same propagation iteration.

After all refreshes succeed, Speca checks the [agent autonomy](../entities/structure.md#identity-and-metadata) of every entity in the iteration, including those that needed no edits. If all use **Act independently**, the iteration completes automatically once Speca applies any pending edits and all [approval conflicts](entity-refresh.md#approval-conflicts) are resolved.

If any entity uses **Ask first**, the user can approve changes one entity at a time or all at once, or give feedback and request a revision. Speca applies an entity’s pending edits to the branch’s worktree once [refresh approval](entity-refresh.md#approval) succeeds. The iteration completes once all changes are approved. If there are no changes, the user approves the iteration itself.

Once the iteration completes, Speca starts the next one if any entities are ready. Propagation finishes when all affected entities are fresh and all edits requested in comments are complete. If a problem blocks propagation, the agent explains it so the user can resolve it and resume.

## Iteration history

For current and completed iterations on a branch, the user can inspect the entities involved, refresh results, content revisions, and approvals. For upcoming iterations, the user can see which dependencies each entity is waiting for.
