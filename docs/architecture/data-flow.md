# Data flow

An operation belongs to the model that starts it. The model publishes changes to whichever views are listening when the result arrives.

## Calls and notifications

A view holds a [GPUI entity handle](https://gpui.rs/docs/concepts/entities/) (`Entity<T>`) to a shared model. For example, the entity tree and editor can each hold an `Entity<EntityStore>` pointing to the same store. The store manages many Speca entities.

| Intent | Mechanism |
| --- | --- |
| Display current state | The view borrows the model with `Entity::read`. |
| Start an operation | A [GPUI action](https://gpui.rs/docs/concepts/actions/) handler calls a typed model method inside `Entity::update`. |
| Refresh dependent views | The model calls `cx.notify()`. GPUI schedules a redraw and runs observers registered with `cx.observe`. |
| Deliver a specific result | The model calls `cx.emit(event)`. Subscribers registered with `cx.subscribe` receive the typed event. |

## A refresh from request to review

1. On `billing`, the entity view asks `BranchSession` to refresh `login`. The session gathers the [refresh inputs](../product/changes/refresh.md#context) and asks `AgentStore` to start the run.
2. `AgentStore` retains the task handle. The agent works in the session’s worktree and records [which versions it read](../specification/changes/entity-refresh.md#dependency-advances-during-refresh).
3. The user [selects `checkout`](../specification/version-control/branch-switching.md). The running task still holds a weak handle to the store on `billing`.
4. The task updates that store on the foreground thread. `AgentStore` emits a completion event. The session on `billing` handles the event and puts the proposal in its `ChangeStore`.
5. When the user returns to `billing`, the review panel reads the pending proposal from the store, even if the panel missed the event.

## Background execution

Use [GPUI tasks](https://gpui.rs/docs/concepts/async/) to separate model access from blocking I/O and expensive computations. Pass owned inputs to `cx.background_spawn`. Await the result in a foreground task created with `cx.spawn`, then use its `WeakEntity` handle to update the original model if it still exists.

Dropping a task handle requests cancellation of the Rust task. Stopping work in an external tool requires a separate request through its adapter.
