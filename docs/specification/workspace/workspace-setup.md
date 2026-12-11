# Setting up a workspace

## Sources

- [Default entity types](../../product/entity-types/bootstrap.md)

## Scenarios

### Start in an empty directory

**When** the user opens an empty directory in Speca

**Then**

- Git reports `main` as the initial branch.
- The directory contains a root `brief.md` and the default type configuration in `.speca/`.
- The workspace root uses **Ask first**.

### Existing root brief

**Given**

- A Git repository has no Speca configuration. Its root `brief.md` contains project notes.

**When** the user opens the repository in Speca

**Then**

- Setup stops and identifies `brief.md` as the conflict.
- The project notes remain intact.
