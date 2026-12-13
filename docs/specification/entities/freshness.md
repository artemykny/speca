# Checking entity freshness

## Sources

- [Entity freshness](../../product/entities/freshness.md)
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
