# Removing a content field

## Sources

- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Entity and content field deletion](../../product/entities/deletion.md)
- [Entity validity](../../product/entities/validity.md)

## Scenarios

### Limit cleanup to the deleted field

**Given**

- `login` and `checkout` are valid `Feature` entities. The optional content field `legacy` is `null` on `login` and `v1` on `checkout`.
- `migration-plan` references both `login.legacy` and `login.owner`. `release-notes` references the whole `checkout` entity.

**When** the user requests removal of `legacy` from `Feature` outside a plan

**Then**

- Speca asks the user to confirm deletion from existing features.
- Both features still have `legacy` until the user confirms.

**When** the user confirms removal

**Then**

- Neither feature has a `legacy` field.
- Both features remain valid.
- The reference from `migration-plan` to `login.owner` still resolves.
- The reference from `release-notes` to `checkout` still resolves.

| User choice | Expected result for `migration-plan` |
| --- | --- |
| Use the default handling | Speca removes the reference to `login.legacy`. |
| Keep references | The reference to `login.legacy` remains unresolved, leaving `migration-plan` invalid. |
