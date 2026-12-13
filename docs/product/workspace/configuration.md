# Workspace configuration

## Workspace contents

A workspace can contain ideas, requirements, designs, code, research, and other content. Users choose what belongs in the workspace and how to organize it.

Users can edit entities directly on an [active branch](../version-control/branches.md#activation). They can [describe changes](../changes/plan.md) and [leave comments](../changes/refresh.md#comments) anywhere in the workspace.

## Repository settings

A workspace uses a Git repository. If the directory has none, Speca creates one with `main` as the initial branch.

The workspace root’s [brief](../entities/brief.md) is `brief.md` at the repository root. In a repository without Speca configuration, setup creates this file or, if it already exists, stops and reports the conflict without overwriting it.

Speca stores settings for [default entity types](../entity-types/default-types.md) and [installed packages](../entity-types/packages.md#installation) in `.speca/` at the repository root.
