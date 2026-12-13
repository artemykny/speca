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

- Speca asks for confirmation to initialize Git and create and commit `brief.md` and the files in `.speca/`.
- The directory still contains only `app.js`.

**When** the user responds to the prompt

**Then**

| Response | Expected result |
| --- | --- |
| Decline | The directory remains unchanged. |
| Confirm | Speca initializes the repository on `main`. The branch stays inactive. |

**When** the user finishes the confirmed setup

**Then**

- The first commit contains only `brief.md` and the configuration files under `.speca/`.
- `app.js` remains intact and untracked.

### Choose the root type from an installed package

**Given**

- An existing repository has no Speca configuration or root `brief.md`.
- The `Product` package defines `Project` with a brief field `goal` and a content field `owner`.

**When** the user starts workspace setup

**Then**

- The user can configure the available entity types.
- Root type selection waits until that configuration is complete.

**When** the user finishes type configuration with `Product` installed

**Then**

- The available root types include `Project`.

**When** the user selects `Project`

**Then**

- The user can fill in `goal` and `owner` for the root.

**When** the user finishes setup with `goal` set to `Simplify checkout` and `owner` set to `Payments`

**Then**

- The workspace opens with a `Project` root.
- Its `brief.md` records the goal `Simplify checkout`.
- Its `owner` field contains `Payments`.
- `.speca/` contains settings for the default types and `Product`.
- The workspace root uses **Ask first**.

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
