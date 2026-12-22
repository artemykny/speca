# Checking entity freshness

## Sources

- [Entity freshness](../../product/entities/freshness.md)
- [Entity dependencies](../../product/entities/dependencies.md)
- [External entities](../../product/entities/external-entities.md)
- [Entity and field versions](../../product/entities/versions.md)
- [Refresh results](../../product/changes/refresh.md#result)
- [Refresh retries](../../product/changes/refresh.md#retries)
- [Propagation iterations](../../product/changes/propagation.md#iterations)

## Scenarios

### Propagate a new feature

**Given**

- The user created `login` and filled in its brief and content. It is valid and all its dependencies are valid and fresh.

**When** the user inspects `login` before its first refresh

**Then**

- `login` is outdated.

**When** the user propagates the creation of `login`

**Then**

- The first iteration starts a refresh of `login`.

**When** the refresh completes with the current brief and dependencies and no outstanding comments

**Then**

- `login` is fresh.

### Check an imported entity before its first refresh

**Given**

- Workspace setup imported `login.md`. Package installation imported the `Feature` definition.
- Neither entity has comments.

**When** Speca checks freshness

**Then**

| Entity | Change since import | Expected status |
| --- | --- | --- |
| `login.md` | None | Fresh |
| `login.md` | Its brief changed | Outdated |
| `Feature` definition | None | Fresh |
| `Feature` definition | A dependency advanced to a new version | Outdated |

### Replace the import baseline after a retry

**Given**

- Workspace setup imported `login.md` with its brief field `intent` at `v1`.
- Editing `intent` advanced its version to `v2`. All dependencies are current and there are no comments.

**When** the first refresh reads `v2` but fails before completing validation

**Then**

- The baseline still records `v1`.
- `login.md` remains outdated.

**When** a retry completes against `v2` without any content edits

**Then**

- The baseline records `v2`.
- `login.md` is fresh.

### Compare with the last completed refresh

**Given**

- The last completed refresh of `sign-in-tests` used the whole `auth-policy` entity at `v1` and `login.limitations` at `v3`.
- The brief was current and there were no unaddressed comments.

**When** Speca checks `sign-in-tests`

**Then**

| Change since refresh | Expected status |
| --- | --- |
| No change | Fresh |
| Only the content of `sign-in-tests` changes | Fresh |
| A brief field advances to a new version | Outdated |
| `auth-policy` advances to `v2` | Outdated |
| `login.limitations` advances to `v4` | Outdated |
| `login.owner` changes and `limitations` stays at `v3` | Fresh |
| `login.owner` at `v3` replaces `login.limitations` | Outdated |
| A reference to `login.owner` is added | Outdated |
| The reference to `auth-policy` is removed | Outdated |
| The user leaves one unaddressed comment | Outdated |

### Check each dependent of an external entity

**Given**

- Workspace entities `A` and `B` are fresh. Their last completed refreshes used external entity `X` at `v1`.

**When** the version of `X` changes to `v2`

**Then**

- Both `A` and `B` become outdated.
- Both references still record `v1`.
- The version IDs of `A` and `B` stay unchanged.

**When** a refresh of `A` completes using `X` at `v2` without changing the content of `A`

**Then**

- `A` records `v2` for `X` and becomes fresh.
- `B` still records `v1` and remains outdated.

### Restore a dependency before refreshing

**Given**

- The user removed the reference to `login.limitations` from `sign-in-tests`. The last refresh used that field at `v3`.
- The brief and other dependencies still match the baseline. There are no comments.

**When** the user adds the reference back before the next refresh

**Then**

| Current version of `login.limitations` | Status of `sign-in-tests` |
| --- | --- |
| `v3` | Fresh |
| `v4` | Outdated |
