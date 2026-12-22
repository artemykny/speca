# Entity dependencies

A dependency can reference only a whole workspace entity, one of its content fields, or an [external entity](external-entities.md). Each reference records the [version ID](versions.md) of the entity or field used.

## Default dependencies

Speca adds these dependencies automatically.

- Each child depends on its parent. Speca omits this reference for a type definition if it would create a [forbidden dependency on the workspace root](validity.md#graph-constraints).
- Every workspace entity except the definition of `Entity type` depends on its [type definition](../entity-types/definition.md).
