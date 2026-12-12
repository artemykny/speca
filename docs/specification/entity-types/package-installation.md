# Installing an entity type package

## Sources

- [Package installation](../../product/entity-types/packages.md#installation)
- [Package dependencies](../../product/entity-types/packages.md#package-dependencies)
- [Repository settings](../../product/workspace/configuration.md#repository-settings)

## Scenarios

### Install and update from Git

**Given**

- The `Product` package contains `Feature` and `Spec` at the remote repository’s `HEAD`.

**When** the user installs `Product` using its repository URL and package path

**Then**

- The workspace includes both `Feature` and `Spec`.
- `.speca/` contains the configuration for `Product`.

**When** the user reinstalls `Product` after a new commit at `HEAD` adds `Milestone`

**Then**

- The workspace now includes `Milestone`.

### Resolve marketplace dependencies

**Given**

- The marketplace offers `Product`, which uses `Writing`. `Writing` in turn uses `Text`.
- None of the three packages is installed.

**When** the user selects `Product` for installation

**Then**

| Package locations | Expected result |
| --- | --- |
| All three in the marketplace repository | `Product`, `Writing`, and `Text` are installed. |
| `Writing` in another repository | `Product` is not installed. |
| Only `Text` in another repository | `Product` is not installed. |
