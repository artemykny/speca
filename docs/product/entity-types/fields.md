# Entity type fields

## Field types in the UI

For both [brief and content fields](../entities/structure.md), the UI supports only the following types.

- Other entity types — each value is a reference to an existing entity of the selected type. Storing this reference does not create a [dependency](../entities/dependencies.md) on that entity.
- Simple types
  - Strings
  - Markdown
  - Selections — values chosen from options defined for the field, such as `draft` or `approved` for a status field.
  - Numbers
  - Booleans
- Arrays of supported types and string-keyed maps of supported types

## Field changes

Adding a field to a type leaves it unset on every existing entity of that type. An unset field makes the entity [invalid](../entities/validity.md), even if the field is optional. To leave an optional field empty, explicitly set it to `null` or mark it empty.

Renaming a field preserves its value on each entity and all incoming references to the field.

When the user confirms removal of a content field from a type, Speca deletes that field from every existing entity of that type. The [deletion rules](../entities/deletion.md) govern confirmation and reference cleanup.

## Selection options

Speca asks for confirmation only when removing an option would make an entity invalid. Entities that used the removed option still display their saved value with an error explaining that the option is no longer available.
