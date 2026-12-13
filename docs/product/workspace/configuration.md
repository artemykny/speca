# Workspace configuration

## Workspace contents

A workspace can contain ideas, requirements, designs, code, research, and other content. Users choose what belongs in the workspace and how to organize it.

Users can edit entities directly on an [active branch](../version-control/branches.md#activation). They can [describe changes](../changes/planning.md) and [leave comments](../changes/entity-refresh.md#comments) anywhere in the workspace.

## Repository settings

A workspace uses a Git repository. If the directory has none, Speca creates one with `main` as the initial branch.

The workspace root’s [brief](../entities/brief.md) is `brief.md` at the repository root. If that file exists in a repository without Speca configuration, Speca stops setup and reports the conflict without overwriting the file.

Speca stores settings for [default entity types](../entity-types/default-types.md) and [installed packages](../entity-types/packages.md#installation) in `.speca/` at the repository root.
