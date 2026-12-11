# Checking entity freshness

## Sources

- [Freshness](../../product/entities/dependencies.md#freshness)

## Scenarios

### Compare with the last completed refresh

**Given**

- `sign-in-tests` was refreshed against `login.limitations` at `v3`. Its brief was current and it had no open comments.

**When** Speca checks `sign-in-tests`

**Then**

| Change since refresh | Expected status |
| --- | --- |
| No change | Fresh |
| The brief is out of date | Outdated |
| `login.limitations` advances to `v4` | Outdated |
| `login.owner` changes and `limitations` stays at `v3` | Fresh |
| The reference now points to `login.owner` at `v3` | Outdated |
| The user leaves one unaddressed comment | Outdated |
