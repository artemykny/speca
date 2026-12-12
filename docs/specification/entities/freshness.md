# Checking entity freshness

## Sources

- [Entity freshness](../../product/entities/freshness.md)

## Scenarios

### Compare with the last completed refresh

**Given**

- The last completed refresh of `sign-in-tests` used the whole `auth-policy` entity at `v1` and `login.limitations` at `v3`.
- The brief was current and there were no unaddressed comments.

**When** Speca checks `sign-in-tests`

**Then**

| Change since refresh | Expected status |
| --- | --- |
| No change | Fresh |
| The brief is out of date | Outdated |
| `auth-policy` advances to `v2` | Outdated |
| `login.limitations` advances to `v4` | Outdated |
| `login.owner` changes and `limitations` stays at `v3` | Fresh |
| `login.owner` at `v3` replaces `login.limitations` | Outdated |
| A reference to `login.owner` is added | Outdated |
| The reference to `auth-policy` is removed | Outdated |
| The user leaves one unaddressed comment | Outdated |
