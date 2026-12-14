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

- While confirmation is pending, the subtree and all three references remain intact.

| Requester | Autonomy of `project` | Expected result |
| --- | --- | --- |
| Parent’s agent | **Ask first** | Speca waits for confirmation. |
| Parent’s agent | **Act independently** | Speca deletes `features` and `login` in one operation without prompting. It removes all three references. |
| User | **Ask first** | Speca waits for confirmation. |
| User | **Act independently** | Speca waits for confirmation. |

**When** the user responds to a pending confirmation

**Then**

| Response | Expected result |
| --- | --- |
| Decline | Both entities remain and all three references still resolve. |
| Confirm with the default handling | Speca deletes the subtree and removes all three references. |
| Confirm and keep references | Speca deletes the subtree. All three references remain unresolved, leaving their owners invalid. |

### Attempt deletion from a dependent

**Given**

- `release-notes` depends on `login` but does not contain it.

**When** the agent for `release-notes` tries to delete `login`

**Then**

- `login` remains in the workspace.
