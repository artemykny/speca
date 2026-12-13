# Integration boundaries

Infrastructure adapters translate Rust values into file formats and tool requests. The calling model supplies the target repository or worktree so the adapter can operate independently of the current selection.

## Workspace data

| Source | What the application reads from it |
| --- | --- |
| Filesystem | Current files, including uncommitted edits and [workspace configuration](../product/workspace/configuration.md) |
| Git | Repository history, worktree locations, and the staging area for each worktree |
| Local storage | Saved [branch contexts](../product/version-control/branch-context.md), references to resumable agent sessions, and [plugin grants](plugin-system.md#permissions) |

For [external changes](../product/version-control/git-operations.md#external-changes), a filesystem notification tells the application what to recheck. The relevant store reads the current state from its source before updating the views.

## Agent operations

The adapter for the [agent engine](../product/agents/engine.md) translates requests into [Speca entity operations](../product/entities/operations.md). It passes the run identity and target entity to the [branch session’s dispatcher](plugin-system.md#operation-dispatch). The adapter returns structured results to the agent and keeps tool output separate from instructions.

## Applying a refresh

`ChangeStore` keeps the text the agent read and its proposed replacement. Editing a live buffer leaves both review snapshots intact. The filesystem adapter reads the current disk version for [conflict resolution](../product/changes/refresh.md#conflicts).

Once the [approval checks](../product/changes/refresh.md#approval) pass, `BranchSession` asks the filesystem adapter to write the accepted edits to its worktree.

## Entity type packages

`EntityTypeStore` reads one [package manifest](plugin-api.md#package-manifest) for both [ways of defining a type](../product/entity-types/definition.md#defining-a-type). It derives standard editors and operations from the schema and registers any explicit plugin bindings alongside them.
