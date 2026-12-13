# Migrating a feature directory to custom entity types

## Sources

- [Default entity types](../../product/entity-types/default-types.md)
- [Entity type definition](../../product/entity-types/definition.md)
- [Entity type packages](../../product/entity-types/packages.md)
- [Direct workspace edits](../../product/workspace/configuration.md#direct-edits)
- [Brief permissions](../../product/entities/brief.md#permissions)
- [Entity deletion](../../product/entities/deletion.md)
- [Renaming children](../../product/entities/structure.md#children)
- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Reuse `features/login` for the new feature

**Given**

- On an active branch, the workspace root contains a `Directory` named `features`. Its only child is a `Directory` named `login`.
- The committed `File` at `features/login/spec.md` describes the intent as `Sign in` and the limitation as `SSO only`.

**When** the user defines `Feature` with a brief field `intent` and a content field `limitations` in a local package

**Then**

- The user can choose `Feature` as a child type when defining `Features`.

**When** the user defines `Features` in the same package as a collection of `Feature` children

**Then**

- The user can create a `Features` entity in the workspace.

**When** the user creates `features_tmp` as a `Features` entity at the workspace root

**Then**

- The root lists `features_tmp` alongside the original `features` directory.

**When** the user creates `login` as a `Feature` under `features_tmp`

**Then**

- `features_tmp/login` is a `Feature`.
- `features/login` is still a `Directory`.

**When** the user saves the new entity’s fields with the values from `features/login/spec.md`

**Then**

- The new `login` has `intent` set to `Sign in`.
- Its `limitations` field contains `SSO only`.
- The original file is still available.

**When** the user confirms deletion of the original `features` directory from the workspace root

**Then**

- The root no longer lists `features`.
- `features_tmp/login` retains both values.

**When** the user renames `features_tmp` to `features`

**Then**

- The same `Features` collection now occupies `features`.
- `features/login` is the new `Feature` with both field values intact.

**When** the user commits the type definitions and the directory replacement together

**Then**

- One Git commit contains both type definitions, the populated collection, and the deletion of the original file.
