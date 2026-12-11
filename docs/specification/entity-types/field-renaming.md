# Renaming a field

## Sources

- [Field changes](../../product/entity-types/definition.md#field-changes)

## Scenarios

### Preserve values and references

**Given**

- The `audience` field contains `Staff` on `login` and `Customers` on `checkout`. Both entities are of type `Feature`.
- `sign-in-tests` references `login.audience`.

**When** the user renames `Feature`’s `audience` field to `users`

**Then**

- `login.users` contains `Staff` and `checkout.users` contains `Customers`.
- The reference from `sign-in-tests` resolves to `login.users`.
