# Validating an entity against its type

## Sources

- [Entity validity](../../product/entities/validity.md)
- [Entity type definition](../../product/entity-types/definition.md)
- [Field types](../../product/entity-types/fields.md#field-types-in-the-ui)

## Scenarios

### Check a feature’s fields and children

**Given**

- The `Feature` brief defines a Markdown field `intent` and an array of `Region` entities named `markets`.
- Its content includes a boolean `public` and a map of numbers `limits` keyed by region.
- Its named child `overview` must be a `Spec`. Its `examples` collection accepts only `Example` entities.
- The `login` feature has valid dependencies. All parts of the feature except the one under review match the definition.

**When** Speca validates `login`

**Then**

| Structure under review | Validity of `login` |
| --- | --- |
| `public` contains the boolean `false` | Valid |
| The brief contains the number `3` in `intent` | Invalid |
| `markets` contains two `Region` entities | Valid |
| `markets` contains a `Region` and a `Spec` | Invalid |
| `public` contains the string `"false"` | Invalid |
| `limits` contains `{"US": 5, "GB": "five"}` | Invalid |
| `overview` is an `Example` | Invalid |
| `examples` contains two `Example` entities and one `Spec` | Invalid |
