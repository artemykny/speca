# Entity type definition

An entity type is a reusable definition of an entity's structure, supported operations, and UI presentation. It defines:

- **Fields** — which brief and content fields are available.
- **Children** — which child entities it can contain, including named children and collections.
- **Operations** — actions users and agents can take, such as editing a content field, adding a child, or running tests.
- **UI presentation** — how the entity is presented in the user interface.

Types use the shared [entity structure](../entities/structure.md) and [entity API](../entities/operations.md).

## Field changes

Adding a field to an entity type leaves it unset on every existing entity of that type. An unset field makes the entity invalid, even if the field is optional. To leave an optional field empty, explicitly set it to `null` or mark it empty.

Renaming a field preserves its value on each entity and any incoming references to the field.

Speca asks for confirmation only when removing a selection option would make an entity invalid. Entities that used the option still display their saved value, with an error explaining that the option is no longer available.

## Removing a type

Before deleting a local type definition or applying a package update that removes a type, Speca migrates every entity of that type. If it cannot migrate them all, Speca reports an error and rolls back the entire deletion or update, including any migrations already made.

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

1. Add `owner` and `notes` as content fields, then assign an owner to `login`.

   ```text
   login (Feature, invalid)
   ├── limitations: SSO only
   ├── owner (required): Identity team
   └── notes (optional): unset
   ```

2. Set `notes` to `null`.

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   ├── owner (required): Identity team
   └── notes (optional): null
   ```

3. Rename `owner` to `maintainer`.

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   ├── maintainer (required): Identity team
   └── notes (optional): null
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
- **Operations** — expose [code integration operations](../entities/operations.md#integrations).
- **UI presentation** — a file tree and test and build output.
