# Application structure

Branch activation determines which sessions `WorkspaceModel` keeps alive. Branch selection determines which models the workspace view observes.

## Workspace

`WorkspaceModel` coordinates operations that span branches. Before a [merge](../specification/version-control/branch-merging.md), it checks the source and target for work in progress in any existing sessions.

`GitStore` supplies history for the whole repository. The workspace view can [show an inactive branch’s history and entities](../specification/version-control/branch-activation.md#inspect-an-inactive-branch-before-activating-it) without creating a `BranchSession`.

For active branches, `EntityTypeStore` resolves local type definitions in the requesting session’s worktree. Two branches can use different revisions of the same type.

## Branch session

`BranchSession` binds operations to a worktree and coordinates the stores involved in each operation.

| Store | Owns |
| --- | --- |
| `EntityStore` | [Workspace entities](../product/entities/structure.md), their versions, and the graph of references between them |
| `BufferStore` | The editable text of each open document |
| `PluginStore` | [Plugin instances](plugin-system.md#instance-lifetime), operation queues, and tool reports for this session |
| `AgentStore` | Agent sessions, task handles, and progress |
| `ChangeStore` | Plans, refresh proposals, review decisions, and propagation iterations |

When [approving several proposals together](../specification/changes/iteration-approval.md#approve-together), `BranchSession` sends the proposed edits from `ChangeStore` and the current graph from `EntityStore` to the domain validator. If the combined edits create a cycle, the validator returns the edges in the cycle. `ChangeStore` can then identify which proposals introduced them.

## Editor views

Two views of `tax.md` on `billing` share a buffer. Each view owns its selection, scroll position, and focus. Opening `tax.md` on `checkout` uses that session’s buffer, even though the relative path is identical.
