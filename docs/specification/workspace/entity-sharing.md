# Sharing entity data through Git

## Sources

- [Shared and local data](../../product/workspace/configuration.md#shared-and-local-data)
- [Agent autonomy](../../product/entities/agent-autonomy.md)
- [Entity freshness](../../product/entities/freshness.md)

## Scenarios

### Compare the same commit across users and branches

**Given**

- On `billing`, `features/login` is a `Feature` with ID `f1`, brief field `intent` set to `Sign in`, and content field `owner` set to `Identity`.
- Its last completed refresh used `auth.policy` at `v2`. The policy has since advanced to `v3`.
- The user set `login` to **Act independently** and left the comment `Cover expired codes` before committing and pushing the changes.

**When** a user inspects `features/login` at that commit

**Then**

- `features/login` is a `Feature` with ID `f1`.
- Its brief still says `Sign in`.
- Its owner is `Identity`.
- Its reference to `auth.policy` records `v2`, so `login` is outdated.

| User | Branch | Autonomy and comments on `login` |
| --- | --- | --- |
| Teammate in a fresh clone | `billing` | Inherited autonomy, no comments |
| Original user | New branch from that commit | Inherited autonomy, no comments |
| Original user | Back on `billing` | **Act independently** and `Cover expired codes` |
