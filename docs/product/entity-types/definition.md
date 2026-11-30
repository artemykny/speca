# Entity type definition

An entity type is a reusable definition of an entity's structure, supported operations, and UI presentation. It defines:

- **Fields** — which brief and content fields are available.
- **Children** — which child entities it can contain, including named children and collections.
- **Operations** — how its own content can be edited; how it can create, delete, and rename children; and any additional actions it supports.
- **UI presentation** — how the entity is presented in the user interface.

Types use the shared [entity structure](../entities/structure.md) and [entity API](../entities/operations.md).

## Field changes

Adding a field to an entity type leaves it unset on every existing entity of that type. Renaming a field preserves its value on each entity and any incoming references to the field.

## Examples

### Feature entity type

A `Feature` type defined through the UI could have:

- **Brief fields** — `intent`, a text field describing what the feature should cover.
- **Content fields** — `limitations`, a text field describing the feature's constraints.
- **Children** — a `specs` collection of `Spec` entities.

### Change the fields of the Feature type

```text
Before
login (Feature)
└── limitations: SSO only
```

1. Add `owner` and `notes` as content fields. Each feature is invalid until a user or agent fills in both.

   ```text
   login (Feature, invalid)
   ├── limitations: SSO only
   ├── owner (required): unset
   └── notes (optional): unset
   ```

2. Fill in the new fields on each feature.

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   ├── owner (required): Identity team
   └── notes (optional): Uses the company identity provider.
   ```

3. Rename `owner` to `maintainer`.

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   ├── maintainer (required): Identity team
   └── notes (optional): Uses the company identity provider.
   ```

4. Remove `notes` and confirm its deletion from existing features. References to `notes` follow the [field deletion rules](../entities/dependencies.md#deleting-an-entity-or-content-field).

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   └── maintainer (required): Identity team
   ```

### Code directory entity type

A custom `Code directory` type could define:

- **Brief fields** — `intent`, a text field describing what the code should implement.
- **Content fields** — none.
- **Children** — a collection of directory and file entities.
- **Operations** — create, delete, and rename children; expose [code integration operations](../entities/operations.md#integrations).
- **UI presentation** — a file tree and test and build output.
