# Setting up a workspace

## Sources

- [Default entity types](../../product/entity-types/bootstrap.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)

## Scenarios

### Start in an empty directory

**When** the user opens an empty directory in Speca

**Then**

- The opened directory is the root of a new Git repository.
- Git reports `main` as the initial branch.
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
