# Application structure

Branch activation determines which sessions `WorkspaceModel` keeps alive. Branch selection determines which models the workspace view observes.

## Workspace

`WorkspaceModel` coordinates operations that span branches. Before a [merge](../specification/version-control/branch-merging.md), it checks for work in progress in both the source and target sessions.

`GitStore` serves the whole repository. It can supply [history for an inactive branch](../specification/version-control/branch-activation.md#inspect-an-inactive-branch-before-activating-it) without creating a session.

`EntityTypeStore` resolves local type definitions in the requesting session’s worktree. Two branches can use different revisions of the same type.

## Branch session

`BranchSession` binds operations to a worktree and coordinates the stores involved in each operation.

| Store | Owns |
| --- | --- |
| `EntityStore` | [Workspace entities](../product/entities/structure.md), their versions, and the graph of references between them |
| `BufferStore` | The editable text of each open document |
| `AgentStore` | Agent sessions, task handles, and progress |
| `ChangeStore` | Plans, refresh proposals, review decisions, and propagation iterations |

When [approving several proposals together](../specification/changes/iteration-approval.md#approve-together), `BranchSession` sends the proposed edits from `ChangeStore` and the current graph from `EntityStore` to the domain validator. If the combined edits create a cycle, the validator returns the edges in the cycle. `ChangeStore` can then identify which proposals introduced them.

## Editor views

Two views of `tax.md` on `main` share a buffer. Each view owns its selection, scroll position, and focus. Opening `tax.md` on `checkout` uses that session’s buffer, even though the relative path is identical.
