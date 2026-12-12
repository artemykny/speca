# Entity validity

Speca checks an entity’s structure against its [type definition](../entity-types/definition.md) and each dependency against the graph constraints. If any check fails, the entity is invalid.

## Graph constraints

- Each reference must resolve to an existing [entity or field](dependencies.md).
- An entity cannot depend on both a whole entity and a content field of that same entity.
- No entity may depend on itself, directly or indirectly.
- A parent cannot depend on its children or their content fields.
