# Updating an installed entity type package

## Sources

- [Package installation](../../product/entity-types/packages.md#installation)
- [Package dependencies](../../product/entity-types/packages.md#package-dependencies)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Removing a type](../../product/entity-types/definition.md#removing-a-type)

## Scenarios

### Update a package with existing instances

**Given**

- The installed `Product` package defines `Feature`, `Spec`, and `Release`.
- Only the valid instance `login` and the field `Release.feature` use `Feature`. Nothing references `Release`.
- The only reference to `Spec` is an empty child collection on `Feature`.
- The same remote repository offers `Calendar`, which defines `DateRange`. The user has yet to install `Calendar`.

**When** the user reinstalls `Product` from the new remote `HEAD`

**Then**

| Changes in the remote package | Expected result |
| --- | --- |
| Add `Milestone` with a `schedule` field of type `DateRange` | Speca installs `Calendar`. The user can create a `Milestone` and set `schedule`. |
| Add the same `Milestone` and remove both `Feature` and `Release` | Speca reports only `login` as blocking removal of `Feature`. The installed `Product` stays unchanged, `Milestone` remains unavailable, and `Calendar` remains uninstalled. |
| Remove `Feature` and keep `Release` | Speca rejects the update and identifies both `login` and `Release.feature` as remaining references to `Feature`. |
| Add a required `owner` field to `Feature` | `login.owner` is unset and `login` is invalid. |
| Remove `Spec` and the collection together | Speca removes both. `login` keeps its type. |

### Check an operation in a local package

**Given**

- An update to the installed `Product` package removes `Spec` and adds `Milestone`.
- The only use of `Spec` is the return type of the `generate` operation on `Report` in the local `Publishing` package.

**When** the user reinstalls `Product`

**Then**

- Speca identifies the return type of `Report.generate` as blocking the update.
- `Spec` stays available.
- `Milestone` remains unavailable.

**When** the user retries the update after changing the return type to a string

**Then**

- Speca removes `Spec` and makes `Milestone` available.
- `Report.generate` still returns a string.

### Reject an update with an indirect dependency in another repository

**Given**

- The installed `Product` package defines `Feature`. The `login` feature has `owner` set to `Identity`.
- `team-directory` references `login.owner`.
- At the remote repository’s `HEAD`, `Product` renames `Feature.owner` to `team` and adds `Milestone`. This type uses `DateRange` from the `Calendar` package in the same repository.
- `Calendar` depends on `Dates` from another repository. Neither dependency is installed.

**When** the user reinstalls `Product`

**Then**

- Speca reports that `Calendar` requires `Dates` from another repository.
- The reference from `team-directory` still resolves to `login.owner` with the value `Identity`.
- `Milestone` is unavailable.
- Neither `Calendar` nor `Dates` is installed.

**When** the user retries the update after the author makes `Calendar` use `Dates` from the same repository as `Product`

**Then**

- Speca installs `Calendar` and `Dates`.
- The user can create a `Milestone`.
- The same reference now resolves to `login.team` with the value `Identity`.
