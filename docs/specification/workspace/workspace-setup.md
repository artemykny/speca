# Setting up a workspace

## Sources

- [Repository settings](../../product/workspace/configuration.md#repository-settings)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Default entity types](../../product/entity-types/default-types.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)

## Scenarios

### Initialize Git on first open

**When** the user first opens a directory without a Git repository in Speca

**Then**

- The opened directory is the root of a new Git repository.
- Git reports `main` as the initial branch.
- The default branch remains inactive in Speca.

### Configure a new or existing repository

**Given**

- The directory has no Speca configuration and no `brief.md` at its root.

**When** the user opens the directory in Speca

**Then**

- The repository root contains a new `brief.md` file.
- `.speca/` contains the default entity type configuration.
- The workspace root uses **Ask first**.

### Existing root brief

**Given**

- A Git repository has no Speca configuration. Its root `brief.md` contains project notes.

**When** the user opens the repository in Speca

**Then**

- Setup stops.
- The conflict report identifies `brief.md`.
- The project notes remain intact.
