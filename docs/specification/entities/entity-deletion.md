# Deleting an entity

## Sources

- [Deleting an entity or content field](../../product/entities/dependencies.md#deleting-an-entity-or-content-field)
- [Graph constraints](../../product/entities/dependencies.md#graph-constraints)

## Scenarios

### Remove incoming references

**Given**

- `features` contains `login`. `release-notes` references `login` and `sign-in-tests` references `login.limitations`.

**When** the agent for `features` deletes `login` outside a plan

**Then**

- `features` no longer lists `login` as a child.

| Parent autonomy | User choice | Expected result |
| --- | --- | --- |
| **Ask first** | Confirm with the default handling | Both references are removed. |
| **Ask first** | Confirm and keep references | Both references remain unresolved, leaving their owners invalid. |
| **Act independently** | None | Both references are removed without a confirmation prompt. |

### Attempt deletion from a dependent

**Given**

- `release-notes` depends on `login` but does not contain it.

**When** the agent for `release-notes` tries to delete `login`

**Then**

- `login` remains in the workspace.
