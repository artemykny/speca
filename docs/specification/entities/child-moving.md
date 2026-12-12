# Moving a child to another parent

## Sources

- [Children](../../product/entities/structure.md#children)
- [Default dependencies](../../product/entities/dependencies.md#default-dependencies)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)
- [Entity freshness](../../product/entities/freshness.md)

## Scenarios

### Archive a feature

**Given**

- `features` and `archive` both accept `Feature` children.
- `features` contains `login`, a fresh `Feature` with two recorded revisions.
- `release-notes` references `login` and `sign-in-tests` references `login.limitations`.

**When** the user moves `login` to `archive`

**Then**

- `features` no longer lists `login` as a child.
- The reference in `release-notes` opens the same entity at `archive/login`.
- The reference in `sign-in-tests` still opens the `limitations` field of `archive/login`.
- Both revisions remain in the history of `login`.
- `archive` replaces `features` as the parent dependency of `login`.
- `login` is outdated because its last completed refresh used `features` as its parent.
