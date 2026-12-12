# Validating dependency references

## Sources

- [Entity validity](../../product/entities/validity.md)
- [Entity dependencies](../../product/entities/dependencies.md)

## Scenarios

### Check a proposed reference

**Given**

- `features` contains `login`. Its content fields are `limitations` and `owner`. Its brief field is `intent`.
- `sign-in-tests` depends on `login.limitations`.
- All entities start valid. Each case adds one reference.

**When** Speca validates the entity that gained the reference

**Then**

| From | To | Expected result |
| --- | --- | --- |
| `sign-in-tests` | `login` | Invalid. The existing field reference overlaps the whole entity. |
| `login` | `login` | Invalid. Direct cycle. |
| `login` | `sign-in-tests` | Invalid. Indirect cycle. |
| `features` | `login` | Invalid. The target is a child. |
| `features` | `login.limitations` | Invalid. The field belongs to a child. |
| `sign-in-tests` | `login.intent` | Invalid. A brief field cannot be a dependency. |
| `sign-in-tests` | Missing entity `billing` | Invalid. The entity does not resolve. |
| `sign-in-tests` | Missing field `login.region` | Invalid. The field does not resolve. |
| `sign-in-tests` | Another content field `login.owner` | Valid. The two references select different fields. |
