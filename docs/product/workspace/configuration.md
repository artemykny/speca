# Workspace configuration

## Workspace contents

A workspace can contain ideas, requirements, designs, code, research, and other content. Users choose what belongs in the workspace and how to organize it.

## Repository settings

A workspace uses a Git repository. If the directory has none, Speca asks the user to confirm setup before changing any files. The prompt describes Git initialization and the files Speca will create and commit. On confirmation, Speca initializes Git on `main` and makes the first commit with only `brief.md`, the configuration files in `.speca/`, and any files setup creates for the [root’s type and content](#root-entity).

The workspace root’s [brief](../entities/brief.md) is `brief.md` at the repository root. In a repository without Speca configuration, setup creates this file or, if it already exists, stops and reports the conflict without overwriting it.

Speca stores settings for [default entity types](../entity-types/default-types.md) and installed packages in `.speca/` at the repository root.

## Root entity

During setup, the user can choose the root’s type from an [entity type marketplace](../entity-types/packages.md#installation). Speca installs the package that defines the selected type, then asks the user to fill in the root’s brief and content fields. If installation fails, Speca reports the cause and creates no root.

If the user skips type selection, Speca creates a local [type definition](../entity-types/definition.md) named `Workspace` in the repository. The root is its only instance and starts with an empty brief and no content fields.

`Workspace` initially allows `Directory`, `File`, `Entity type`, and `Entity type package` children. Users can later edit the definition to add brief and content fields, named children, and collections. Changes apply only to that workspace.

## Direct edits

Users can edit workspace entities directly on an [active branch](../version-control/branches.md#activation). Speca writes their edits to disk only when they save the file. Unsaved edits in an affected file pause refresh approval and remain in the editor. After the user saves, Speca [checks for conflicts](../changes/refresh.md#conflicts).

## Shared and local data

Git tracks each workspace entity’s ID, type, path, brief, content, dependencies, and [freshness baseline](../entities/freshness.md). Speca keeps [autonomy overrides](../entities/agent-autonomy.md) and [entity comments](../changes/refresh.md#comments) local to each user and branch.
