# Workspace configuration

## Workspace contents

A workspace can contain ideas, requirements, designs, code, research, and other content. Users choose what belongs in the workspace and how to organize it.

Users can [plan changes](../changes/plan.md) and [leave comments](../changes/refresh.md#comments) on entities.

## Repository settings

A workspace uses a Git repository. If the directory has none, Speca asks the user to confirm setup before changing any files. The prompt describes Git initialization and the files Speca will create and commit. On confirmation, Speca initializes Git on `main` and makes the first commit with only `brief.md` and the configuration files in `.speca/`.

The workspace root’s [brief](../entities/brief.md) is `brief.md` at the repository root. In a repository without Speca configuration, setup creates this file or, if it already exists, stops and reports the conflict without overwriting it.

Speca stores settings for [default entity types](../entity-types/default-types.md) and [installed packages](../entity-types/packages.md#installation) in `.speca/` at the repository root.

## Root entity

During setup, the user configures the available entity types before choosing the [type](../entity-types/definition.md) of the workspace root. The user then fills in the brief and content fields that the chosen type defines.

## Direct edits

Users can edit workspace entities directly on an [active branch](../version-control/branches.md#activation). Speca writes their edits to disk only when they save the file. Unsaved edits in an affected file pause plan or refresh approval and remain in the editor. After the user saves, Speca checks the saved version before applying the proposal.

## Shared and local data

Git tracks each workspace entity’s ID, type, path, brief, content, dependencies, and [freshness baseline](../entities/freshness.md). Speca keeps [autonomy overrides](../entities/agent-autonomy.md) and comments local to each user and branch.
