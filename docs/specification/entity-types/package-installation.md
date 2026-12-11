# Installing an entity type package

## Sources

- [Installing entity type packages](../../product/entity-types/installation.md)
- [Workspace configuration](../../product/workspace/configuration.md)

## Scenarios

### Install and update from Git

**Given**

- The `Product` package contains `Feature` and `Spec` at the remote repository’s `HEAD`.

**When** the user installs `Product` using its repository URL and package path

**Then**

- Both types are available. The workspace package configuration is in `.speca/`.

**When** the user reinstalls `Product` after a new commit at `HEAD` adds `Milestone`

**Then**

- The workspace now includes `Milestone`.

### Resolve marketplace dependencies

**Given**

- The marketplace offers `Product`, which uses `Writing`. `Writing` in turn uses `Text`.

**When** the user selects `Product` for installation

**Then**

| Package locations | Expected result |
| --- | --- |
| All three in the marketplace repository | Speca installs `Product`, `Writing`, and `Text`. |
| `Writing` in another repository | Speca cannot install `Product`. |
| Only `Text` in another repository | The indirect dependency prevents installation. |
