# Following dependency references

## Sources

- [Workspace navigation](../../product/workspace/navigation.md)
- [Entity dependencies](../../product/entities/dependencies.md)

## Scenarios

### Compare a field with the version in use

**Given**

- `sign-in-tests` references version `v2` of the `limitations` field on `login`. The field is now at `v3`.

**When** the user inspects the dependencies of `sign-in-tests`

**Then**

- The reference identifies `login.limitations`.
- The user can compare the recorded version `v2` with the current version `v3`.

**When** the user follows the reference to `login`

**Then**

- `login` opens.
- Its list of dependents includes `sign-in-tests`.

**When** the user follows that entry

**Then**

- `sign-in-tests` is open again.
