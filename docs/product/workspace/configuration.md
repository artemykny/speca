# Workspace configuration

A workspace can contain ideas, requirements, designs, code, research, and other content. Users choose what belongs in the workspace and how to organize it.

## Repository settings

A workspace uses a Git repository. Repositories initialized by Speca start on `main`.

The workspace root’s [brief](../entities/brief.md) is `brief.md` at the repository root. An existing file at that path blocks setup in a repository without Speca configuration.

Speca stores settings for [default entity types](../entity-types/default-types.md) and [installed packages](../entity-types/packages.md#installation) in `.speca/` at the repository root.
