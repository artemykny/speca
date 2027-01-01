# Workspace configuration

## Workspace contents

A workspace can contain ideas, requirements, designs, code, research, and other content. Users choose what belongs in the workspace and how to organize it.

## Repository settings

A workspace uses a Git repository. Speca leaves the directory unchanged until the user confirms workspace initialization.

If the directory has no Git repository, the confirmation prompt describes Git initialization and the files Speca will create and commit. The initial branch name defaults to `main`. The user can change it before confirming.

On confirmation, Speca initializes Git with the chosen branch name. The first commit includes only `brief.md`, the configuration files in `.speca/`, and the [local root type definition](#root-entity) if Speca creates one.

Setup creates the root entity’s [brief](../entities/brief.md) as an empty `brief.md` at the repository root. If this file already exists in a repository without Speca configuration, Speca stops and reports the conflict without overwriting it.

Speca stores settings for [default entity types](../entity-types/default-types.md) and installed packages in `.speca/` at the repository root.

## Root entity

During setup, the user can choose the root’s type from an [entity type marketplace](../entity-types/packages.md#installation). Speca installs the package that defines the selected type. If installation fails, Speca reports the cause and creates no root.

Setup leaves the root’s brief and content fields unset. Users can [fill them in](#direct-edits) only after Speca initializes the workspace.

If the user skips type selection, Speca creates a local [type definition](../entity-types/definition.md) named `Workspace` in the repository. The root is its only instance and starts with no content fields.

`Workspace` initially allows `Directory`, `File`, `Entity type`, and `Entity type package` children. Users can later edit the definition to add brief and content fields, named children, and collections. Changes apply only to that workspace.

## Direct edits

Users can edit workspace entities directly on an [active branch](../version-control/branches.md#activation). Speca writes their edits to disk only when they save the file. Unsaved edits in an affected file pause refresh approval and remain in the editor. After the user saves, Speca [checks for conflicts](../changes/refresh.md#conflicts).

## Shared and local data

Git tracks each workspace entity’s ID, type, path, brief, content, dependencies, and [freshness baseline](../entities/freshness.md). Speca keeps [autonomy overrides](../entities/agent-autonomy.md) and [entity comments](../changes/refresh.md#comments) local to each user and branch.
