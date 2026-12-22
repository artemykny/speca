# Validating dependency references

## Sources

- [Entity validity](../../product/entities/validity.md)
- [Entity dependencies](../../product/entities/dependencies.md)
- [External entities](../../product/entities/external-entities.md)

## Scenarios

### Add a reference directly

**Given**

- The workspace root uses `Project`. Its child `features` has a content field `summary` and contains `login`.
- `login` is a `Feature` with content fields `limitations` and `owner` and a brief field `intent`.
- `sign-in-tests` depends on `login.limitations`.
- `receipt` depends on `checkout`, which depends on `tax`.
- All entities start valid.

**When** the user tries to add one dependency directly

**Then**

- For each rejected edit, Speca identifies the offending references and leaves the source entity unchanged.

| From | To | Expected result |
| --- | --- | --- |
| `sign-in-tests` | `login` | Rejected. The existing field reference overlaps the whole entity. |
| `login` | `features.summary` | Rejected. The parent dependency already covers all of `features`. |
| `login` | `login` | Rejected. Speca shows `login → login`. |
| `login` | `login.owner` | Rejected. Speca shows the cycle from `login` back to itself through `login.owner`. |
| `tax` | `checkout` | Rejected. Speca shows `tax → checkout → tax`. |
| `tax` | `receipt` | Rejected. Speca shows `tax → receipt → checkout → tax`. |
| `login` | `sign-in-tests` | Rejected. Speca shows `login → sign-in-tests → login` and identifies `login.limitations` as the return reference. |
| `features` | `login` | Rejected. The target is a child. |
| `features` | `login.limitations` | Rejected. The field belongs to a child. |
| `Feature` definition | Workspace root | Rejected. The definition would depend directly on the root. |
| `Feature` definition | `features` | Rejected. The definition would depend on the root through `features`. |
| `sign-in-tests` | `login.intent` | Rejected. A brief field cannot be a dependency. |
| A workspace entity | External entity `X` at `v1` | Accepted. The reference records `v1`. |
| `sign-in-tests` | Missing entity `billing` | Rejected. The entity does not resolve. |
| `sign-in-tests` | Missing field `login.region` | Rejected. The field does not resolve. |
| `sign-in-tests` | Another content field `login.owner` | Accepted. Both field references resolve. |
