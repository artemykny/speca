# Integration boundaries

Infrastructure adapters translate Rust values into file formats and tool requests. The calling model supplies the target repository or worktree so the adapter can operate independently of the current selection.

## Workspace data

| Source | What the application reads from it |
| --- | --- |
| Filesystem | Current files, including uncommitted edits and [workspace configuration](../product/workspace/configuration.md) |
| Git | Repository history, worktree locations, and the staging area for each worktree |
| Local storage | Saved [branch contexts](../product/version-control/branch-context.md) and references to resumable agent sessions |

For [external changes](../product/version-control/git-operations.md#external-changes), a filesystem notification tells the application what to recheck. The relevant store reads the current state from its source before updating the views.

## Agent operations

The adapter for the [agent engine](../product/agents/engine.md) translates requests into [Speca entity operations](../product/entities/operations.md). The branch session resolves the target entity and its type. A type-specific operation, such as running a test, goes to the integration that implements it.

## Applying a refresh

`ChangeStore` keeps the text the agent read and its proposed replacement. Editing a live buffer leaves both review snapshots intact. The filesystem adapter reads the current disk version for [conflict resolution](../product/changes/entity-refresh.md#approval-conflicts).

Once the [approval checks](../product/changes/propagation.md#running-an-iteration) pass, `BranchSession` asks the filesystem adapter to write the accepted edits to its worktree.

## Entity type packages

`EntityTypeStore` exposes one interface for [types defined in the UI or with the JavaScript SDK](../product/entity-types/creation.md#define-an-entity-type). The JavaScript runtime and the interface for rendering custom components in GPUI remain open decisions.
