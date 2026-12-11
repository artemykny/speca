# Moving a child to another parent

## Sources

- [Children](../../product/entities/structure.md#children)
- [Entity dependencies](../../product/entities/dependencies.md)

## Scenarios

### Archive a feature

**Given**

- `features` and `archive` both accept `Feature` children.
- `features` contains `login` with two recorded revisions. `release-notes` references it.

**When** the user moves `login` to `archive`

**Then**

- `features` no longer lists `login` as a child.
- The reference in `release-notes` opens the same entity at `archive/login`.
- Both revisions remain in the history of `login`.
- The parent dependency of `login` now points to `archive`.
