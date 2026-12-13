# Following dependency references

## Sources

- [Entity dependencies](../../product/entities/dependencies.md)
- [Entity and field versions](../../product/entities/versions.md)

## Scenarios

### Follow a reference in both directions

**Given**

- `login` is at `v5`. Its `limitations` field is at `v3`.

**When** the user inspects the dependencies of `sign-in-tests`

**Then**

| Recorded reference from `sign-in-tests` | Versions the user can compare |
| --- | --- |
| Whole entity at `v4` | `login` at `v4` and `v5`. |
| Content field at `v2` | `login.limitations` at `v2` and `v3`. |

**When** the user follows the reference to `login`

**Then**

- `login` opens.
- Its list of dependents includes `sign-in-tests`.

**When** the user follows that entry

**Then**

- `sign-in-tests` is open again.
