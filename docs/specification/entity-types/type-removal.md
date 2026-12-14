# Removing an entity type

## Sources

- [Removing a type](../../product/entity-types/definition.md#removing-a-type)
- [Field types](../../product/entity-types/fields.md#field-types-in-the-ui)

## Scenarios

### One remaining instance

**Given**

- `login` is the only remaining entity of type `Feature`.

**When** the user tries to delete `Feature`

**Then**

- The `Feature` definition still exists.
- `login` retains its type.

### Check references from another type

**Given**

- A local package defines `Feature` and `Spec`. No `Spec` instances exist. Any references to `Spec` are in `Feature`.

**When** the user tries to remove `Spec`

**Then**

| Remaining use in `Feature` | Expected result |
| --- | --- |
| A content field of type `Spec` | Removal blocked. |
| A brief field containing an array of `Spec` entities | Removal blocked. |
| A content field mapping string keys to `Spec` entities | Removal blocked. |
| An empty collection of `Spec` children | Removal blocked. |
| A named child `overview` of type `Spec` | Removal blocked. |
| An operation accepting a `Spec` argument | Removal blocked. |
| An operation returning a `Spec` | Removal blocked. |
| None | Speca removes `Spec` and keeps `Feature`. |
