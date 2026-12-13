# Tracking entity revisions

## Sources

- [Entity and field versions](../../product/entities/versions.md)
- [Brief permissions](../../product/entities/brief.md#permissions)
- [Default operations](../../product/entities/operations.md#default-operations)
- [Identity and metadata](../../product/entities/structure.md#identity-and-metadata)
- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Check which edits change version IDs

**Given**

- `login` has content fields `limitations` and `owner`, a brief field `intent`, and a dependency on `auth`.
- Its child `login-spec` has a brief field named `intent`.
- Before each case, the parent’s agent records the version IDs of `login` and all its fields.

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
| Change the agent autonomy of `login` | None. |

### Follow a worktree revision into history

**Given**

- The committed revision of `login` is `v1`.
- A staged edit to `login.limitations` changed its field version to `f2` and the entity version to `v2`. There are no unstaged edits.

**When** the user commits the staged edit

**Then**

- The current version of `login` is still `v2`.
- The version of `login.limitations` is still `f2`.

**When** the agent lists the version history of `login`

**Then**

- The history includes `v1` and `v2`.
- The revision IDs differ from the Git commit hashes.
