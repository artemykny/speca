# Tracking entity revisions

## Sources

- [Version IDs](../../product/entities/structure.md#version-id)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Separate content changes from metadata changes

**Given**

- `login` has content fields `limitations` and `owner`, a brief field `intent`, and a dependency on `auth`.
- The agent records the entity and field version IDs before each case.

**When** the user makes a single change

**Then**

| Change | Version IDs that change on `login` |
| --- | --- |
| Edit `limitations` without committing | The entity and `limitations`. |
| Edit `intent` | Only the brief field `intent`. |
| Add a reference to `policy` | None. |
| Update the recorded version of `auth` | None. |

### Inspect committed revisions

**Given**

- Two Git commits contain distinct revisions of `login`.

**When** the agent lists the version history of `login`

**Then**

- The history includes a revision ID for each committed version.
- The revision IDs differ from the Git commit hashes.
