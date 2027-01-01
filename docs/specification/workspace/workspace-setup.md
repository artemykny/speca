# Setting up a workspace

## Sources

- [Repository settings](../../product/workspace/configuration.md#repository-settings)
- [Root entity](../../product/workspace/configuration.md#root-entity)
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
| Confirm | Speca initializes Git on `main` and commits only the listed files. The branch stays inactive. `app.js` remains intact and untracked. |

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
- The user can fill in `goal` and `stage` for the root.

**When** the user finishes setup with `goal` set to `Simplify checkout` and `stage` set to `Planning`

**Then**

- The root uses the `Project` definition from `Product`.
- Speca creates no local `Workspace` definition.
- The root `brief.md` records `Simplify checkout`.
- The root’s `stage` is `Planning`.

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
