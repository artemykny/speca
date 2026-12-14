# Tracking entity revisions

## Sources

- [Entity and field versions](../../product/entities/versions.md)
- [Brief permissions](../../product/entities/brief.md#permissions)
- [Default operations](../../product/entities/operations.md#default-operations)
- [Identity and metadata](../../product/entities/structure.md#identity-and-metadata)
- [Shared and local data](../../product/workspace/configuration.md#shared-and-local-data)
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
- A staged edit to `login.limitations` changed its field version to `f2` and the entity version to `v2`.

**When** the user commits the staged edit

**Then**

| Worktree before the commit | Current versions after the commit |
| --- | --- |
| No further edits | `login` stays at `v2` and `login.limitations` at `f2`. |
| A second, unstaged edit advanced `login.limitations` to `f3` and `login` to `v3` | `login` stays at `v3` and `login.limitations` at `f3`. |

**When** the agent lists the version history of `login`

**Then**

- The history includes `v1` and the newly committed `v2`.
- The revision IDs differ from the Git commit hashes.

### Recover separate revision histories from the same commits

**Given**

- A teammate opens a fresh clone with three commits.
- The first commit created `login` at `L1` and `checkout` at `C1`.
- The second changed both entities’ content, advancing `login` to `L2` and `checkout` to `C2`.
- The third revised the brief of `login` and changed the tax example in `checkout`, advancing `checkout` to `C3`.

**When** the agent lists an entity’s version history

**Then**

| Entity | Current version | Distinct revision IDs in its history |
| --- | --- | --- |
| `login` | `L2` | `L1`, `L2` |
| `checkout` | `C3` | `C1`, `C2`, `C3` |
