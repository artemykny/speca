# Tracking entity revisions

## Sources

- [Entity and field versions](../../product/entities/versions.md)
- [Brief permissions](../../product/entities/brief.md#permissions)
- [Default operations](../../product/entities/operations.md#default-operations)

## Scenarios

### Check which edits change version IDs

**Given**

- `login` has content fields `limitations` and `owner`, a brief field `intent`, and a dependency on `auth`.
- Its child `login-spec` has a brief field named `intent`.
- Before each case, the agent records the version IDs of `login` and all its fields.

**When** the user makes a single change

**Then**

| Change | Version IDs that change on `login` |
| --- | --- |
| Edit `login.limitations` without committing | The entity and `limitations`. |
| Edit the brief field `login.intent` | Only the brief field `intent`. |
| Add `recovery-spec` as a child of `login` | None. |
| Remove `login-spec` from `login` | None. |
| Edit the brief field `login-spec.intent` | None. |
| Add a reference to `policy` | None. |
| Update the recorded version of `auth` | None. |

### Inspect committed revisions

**Given**

- Two Git commits contain distinct revisions of `login`.

**When** the agent lists the version history of `login`

**Then**

- The history includes a revision ID for each committed version.
- The revision IDs differ from the Git commit hashes.
