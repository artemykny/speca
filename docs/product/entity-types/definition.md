# Entity type definition

An entity type is a reusable definition that specifies the following.

- **[Fields](fields.md)** — which brief and content fields are available.
- **Children** — which child entities it can contain, including named children and collections.
- **Operations** — actions users and agents can take, such as editing a content field, adding a child, or running tests.
- **UI presentation** — how the entity appears in the user interface.

Types use the shared [entity structure](../entities/structure.md) and [entity API](../entities/operations.md).

## Defining a type

- **UI** — Speca derives the entity’s UI and operations from the types the user selects.
- **SDK** — Authors write plugins to define custom views and operations. Rust is the only supported plugin language.

## Removing a type

Speca blocks removal if any reference to the type would remain after the change. References include existing instances and uses in field definitions, child collections, named children, and operation signatures.
