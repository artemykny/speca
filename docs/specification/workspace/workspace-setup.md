# Setting up a workspace

## Sources

- [Repository settings](../../product/workspace/configuration.md#repository-settings)
- [Root entity](../../product/workspace/configuration.md#root-entity)
- [Direct edits](../../product/workspace/configuration.md#direct-edits)
- [Package installation](../../product/entity-types/packages.md#installation)
- [Branch activation](../../product/version-control/branches.md#activation)
- [Default entity types](../../product/entity-types/default-types.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)

## Scenarios

### Confirm the first commit

**Given**

- The directory contains only `app.js`.

**When** the user opens the directory in Speca

**Then**

- Speca asks to initialize Git and commit `brief.md`, the configuration files in `.speca/`, and the new `Workspace` definition under `entity_types/`.
- The directory still contains only `app.js`.

**When** the user responds to the prompt

**Then**

| Response | Expected result |
| --- | --- |
| Decline | The directory remains unchanged. |
| Confirm without changing the branch name | Speca initializes Git on `main`. |
| Confirm after changing the branch name to `trunk` | Speca initializes Git on `trunk`. |

In both confirmation cases, Speca commits only the listed files. The branch stays inactive. `app.js` remains intact and untracked.

### Let Speca create a local root type

**Given**

- An existing repository has no Speca configuration or root `brief.md`.

**When** the user completes setup without selecting a type

**Then**

- The workspace opens without requiring type configuration or field values.
- The root uses an editable `Workspace` type local to this repository.
- Its definition allows `Directory`, `File`, `Entity type`, and `Entity type package` children.
- The root has an empty `brief.md` and no content fields.
- The root uses **Ask first**.
- `.speca/` contains settings for the default types.

### Choose a root type from the marketplace

**Given**

- The marketplace lists `Project` from the `Product` package.
- `Project` defines a brief field `goal` and a content field `stage`.

**When** the user selects `Project` from the marketplace during setup

**Then**

- Speca installs `Product`.
- The user cannot enter values for `goal` or `stage` during setup.
- Speca has not created, modified, or deleted any files in the repository since setup began.

**When** the user confirms workspace initialization

**Then**

- The root uses the `Project` definition from `Product`.
- `.speca/` contains the settings for `Product`.
- Speca creates no local `Workspace` definition.
- The workspace opens with an empty root `brief.md`.
- Both `goal` and `stage` are unset.

**When** the user opens the root on an active branch

**Then**

- The user can fill in `goal` and `stage`.

### Package installation fails

**When** Speca cannot install the package that defines the selected root type

**Then**

- Speca reports why installation failed.
- The repository still has no workspace root.

### Existing root brief

**Given**

- The repository’s root `brief.md` contains `Document checkout`.

**When** the user opens the repository in Speca

**Then**

- The file stays intact.

| Repository state | Expected result |
| --- | --- |
| No Speca configuration | Setup stops. The conflict report identifies `brief.md`. |
| Already configured | The workspace opens with `Document checkout` as its root brief. |

### Root brief appears before confirmation

**Given**

- The directory had no Git repository or root `brief.md` when the user opened it in Speca.
- While Speca waits for confirmation, another process creates `brief.md` at the directory root.

**When** the user confirms workspace initialization

**Then**

- Speca reports that `brief.md` already exists.
- Setup stops before the first commit.
- Speca leaves the new file unchanged.
