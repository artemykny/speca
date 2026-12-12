# Removing a content field

## Sources

- [Changing the fields of a type](../../product/entity-types/definition.md#change-the-fields-of-the-feature-type)
- [Entity and content field deletion](../../product/entities/deletion.md)
- [Entity validity](../../product/entities/validity.md)

## Scenarios

### Limit cleanup to the deleted field

**Given**

- `login` and `checkout` have a `legacy` field defined by `Feature`.
- `migration-plan` references both `login.legacy` and `login.owner`. `release-notes` references the whole `checkout` entity.

**When** the user confirms removal of `legacy` from `Feature` outside a plan

**Then**

- Neither feature has a `legacy` field.
- The reference from `migration-plan` to `login.owner` still resolves.
- The reference from `release-notes` to `checkout` still resolves.

| User choice | Expected result for `migration-plan` |
| --- | --- |
| Use the default handling | Speca removes the reference to `login.legacy`. |
| Keep references | The reference to `login.legacy` remains unresolved, leaving `migration-plan` invalid. |
