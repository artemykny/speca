# Entity validity

Speca checks an entity’s structure against its [type definition](../entity-types/definition.md) and each dependency against the graph constraints. If any check fails, the entity is invalid.

## Graph constraints

- Each reference must resolve to an existing [entity or field](dependencies.md).
- An entity cannot depend on both a whole entity and a content field of that same entity.
- No entity may depend on itself, directly or indirectly.
- A parent cannot depend on its children or their content fields.
- A type definition cannot depend on the workspace root, directly or indirectly.

Speca rejects direct dependency edits that introduce a violation and identifies the offending references. It also blocks [moves](structure.md#children) that would create a dependency cycle. For a cycle, it shows the full path back to the starting entity.
