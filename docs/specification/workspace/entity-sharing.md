# Sharing entity data through Git

## Sources

- [Shared and local data](../../product/workspace/configuration.md#shared-and-local-data)
- [External entity discovery and persistence](../../product/entities/external-entities.md#discovery-and-persistence)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Entity freshness](../../product/entities/freshness.md)
- [Refresh results](../../product/changes/refresh.md#result)
- [Entity and field versions](../../product/entities/versions.md)

## Scenarios

### Compare the same commit across users and branches

**Given**

- On `billing`, `features/login` is a `Feature` with ID `f1`, brief field `intent` set to `Sign in`, and content field `owner` set to `Identity`.
- Its last completed refresh used `auth.policy` at `v2`. Its brief and all dependencies are still current.
- The user set `login` to **Act independently** and left the comment `Cover expired codes` before committing and pushing the changes.

**When** a user inspects `features/login` at that commit

**Then**

- `features/login` is a `Feature` with ID `f1`.
- Its brief still says `Sign in`.
- Its owner is `Identity`.
- Its reference to `auth.policy` records `v2`.

| User | Branch | Autonomy and comments on `login` | Freshness |
| --- | --- | --- | --- |
| Teammate in a fresh clone | `billing` | Inherited autonomy, no comments | Fresh |
| Original user | New branch from that commit | Inherited autonomy, no comments | Fresh |
| Original user | Back on `billing` | **Act independently** and `Cover expired codes` | Outdated |

### Share an external dependency by reference

**Given**

- Workspace entity `A` depends on external entity `X` at `v1`. The external source places `X` under `Y`.

**When** the author commits the dependency

**Then**

- The commit records the ID of `X` and version ID `v1` in the dependencies of `A`.
- The commit contains no copy of the external content or hierarchy.

**When** a teammate follows the reference to `X` in a fresh clone with access to the source

**Then**

- The integration resolves the saved ID to `X` without the author’s cache.
- The integration reconstructs the relationship between `Y` and `X` from the source.

### Share a refresh that required no content edits

**Given**

- The last completed refresh of `login` used the brief field `intent` at `v1`. The entity’s content is at `v5`.
- The author committed and pushed `intent` at `v2` without refreshing `login` again. All dependencies are current.

**When** a teammate opens that commit in a fresh clone

**Then**

- The current version of `intent` is `v2`.
- The freshness baseline still records `v1`.
- The teammate sees `login` as outdated.

**When** the teammate opens the author’s next commit after a refresh against `v2` completed without content edits

**Then**

- The baseline now records `intent` at `v2`.
- The entity’s version ID is still `v5`.
- The teammate sees `login` as fresh.
