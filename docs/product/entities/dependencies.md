# Entity dependencies

A dependency can reference only a whole entity or one of its content fields. Each reference records the [version ID](versions.md) of the entity or field used.

Users can follow references in either direction and compare the recorded version with the current one.

## Default dependencies

Speca adds these dependencies automatically.

- Each child depends on its parent. Speca omits this reference for a type definition if it would create a [forbidden dependency on the workspace root](validity.md#graph-constraints).
- Every entity except the definition of `Entity type` depends on its [type definition](../entity-types/definition.md).
