# Moving a child to another parent

## Sources

- [Children](../../product/entities/structure.md#children)
- [Default dependencies](../../product/entities/dependencies.md#default-dependencies)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)
- [Entity freshness](../../product/entities/freshness.md)
- [Agent autonomy](../../product/entities/agent-autonomy.md)

## Scenarios

### Archive a feature

**Given**

- `features` and `archive` both accept `Feature` children. They use **Ask first** and **Act independently**, respectively.
- `features` contains `login`, a fresh `Feature` with two recorded revisions. Its child `login-spec` has no autonomy override.
- `release-notes` references `login` and `sign-in-tests` references `login.limitations`.

**When** the user moves `login` to `archive`

**Then**

- `features` no longer lists `login` as a child.
- The reference in `release-notes` opens the same entity at `archive/login`.
- The reference in `sign-in-tests` still opens the `limitations` field of `archive/login`.
- Both revisions remain in the history of `login`.
- `archive` replaces `features` as the parent dependency of `login`.
- `login` is outdated because its last completed refresh used `features` as its parent.

| Setting on `login` before the move | Effective setting on `login` and `login-spec` after the move |
| --- | --- |
| Inherited **Ask first** | **Act independently** |
| Explicit **Ask first** | **Ask first** |

### Block a move that would create a dependency cycle

**Given**

- `features` contains `login`, a fresh `Feature`. The destination `archive` accepts `Feature` children.
- `test-plan` depends on `login.limitations`. All entities are valid.

**When** the user tries to move `login` to `archive`

**Then**

- `login` stays at `features/login` with `features` as its parent dependency.
- The existing references still resolve.
- `login` stays fresh.

| Existing dependency of `archive` | Cycle Speca shows |
| --- | --- |
| `login` | `login → archive → login` |
| `test-plan` | `login → archive → test-plan → login` through `login.limitations` |
