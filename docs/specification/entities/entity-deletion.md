# Deleting an entity

## Sources

- [Entity and content field deletion](../../product/entities/deletion.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Entity validity](../../product/entities/validity.md)

## Scenarios

### Delete a subtree and handle incoming references

**Given**

- `project` contains `features`, which contains `login`. The user has set `features` to **Ask first**.
- Outside this subtree, `overview` references `features`, `release-notes` references `login`, and `test-plan` references `login.limitations`.

**When** the user or the parent’s agent asks `project` to delete `features` outside a plan

**Then**

- When deletion proceeds, one operation removes both `features` and `login` from the workspace.

| Requester | Autonomy of `project` | User choice | Expected result |
| --- | --- | --- | --- |
| Parent’s agent | **Ask first** | No response yet | Speca asks for confirmation. The subtree and all references remain. |
| Parent’s agent | **Ask first** | Confirm with the default handling | Speca deletes the subtree and removes all three references. |
| Parent’s agent | **Ask first** | Confirm and keep references | Speca deletes the subtree. All three references remain unresolved, leaving their owners invalid. |
| Parent’s agent | **Act independently** | None | Speca deletes the subtree and removes all three references without a confirmation prompt. |
| User | **Act independently** | No response yet | Speca asks for confirmation. The subtree and all references remain. |

### Attempt deletion from a dependent

**Given**

- `release-notes` depends on `login` but does not contain it.

**When** the agent for `release-notes` tries to delete `login`

**Then**

- `login` remains in the workspace.
