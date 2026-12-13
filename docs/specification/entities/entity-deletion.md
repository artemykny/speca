# Deleting an entity

## Sources

- [Entity and content field deletion](../../product/entities/deletion.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Entity validity](../../product/entities/validity.md)

## Scenarios

### Remove incoming references

**Given**

- `features` contains `login`. The user has set `login` to **Ask first**.
- `release-notes` references `login` and `sign-in-tests` references `login.limitations`.

**When** the user or the parent’s agent asks `features` to delete `login` outside a plan

**Then**

- Once Speca deletes `login`, `features` no longer lists it as a child.

| Requester | Parent autonomy | User choice | Expected result |
| --- | --- | --- | --- |
| Parent’s agent | **Ask first** | No response yet | Speca asks for confirmation. `login` and both references remain. |
| Parent’s agent | **Ask first** | Confirm with the default handling | Speca deletes `login` and removes both references. |
| Parent’s agent | **Ask first** | Confirm and keep references | Speca deletes `login`. Both references remain unresolved, leaving their owners invalid. |
| Parent’s agent | **Act independently** | None | Speca deletes `login` and removes both references without a confirmation prompt. |
| User | **Act independently** | No response yet | Speca asks for confirmation. `login` and both references remain. |

### Attempt deletion from a dependent

**Given**

- `release-notes` depends on `login` but does not contain it.

**When** the agent for `release-notes` tries to delete `login`

**Then**

- `login` remains in the workspace.
