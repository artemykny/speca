# Removing a content field

## Sources

- [Changing the fields of a type](../../product/entity-types/definition.md#change-the-fields-of-the-feature-type)
- [Deleting an entity or content field](../../product/entities/dependencies.md#deleting-an-entity-or-content-field)

## Scenarios

### Limit cleanup to the deleted field

**Given**

- `login` and `checkout` have a `legacy` field defined by `Feature`.
- `migration-plan` references both `login.legacy` and `login.owner`. `release-notes` references the whole `checkout` entity.

**When** the user confirms removal of `legacy` from `Feature` with the default reference handling

**Then**

- Neither feature has a `legacy` field.
- `migration-plan` no longer references `login.legacy`.
- Its reference to `login.owner` still resolves.
- The reference from `release-notes` to `checkout` still resolves.
