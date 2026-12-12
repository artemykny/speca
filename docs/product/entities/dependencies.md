# Entity dependencies

A dependency can reference only a whole entity or one of its content fields. For example, a specification can depend on another feature’s `limitations` field. Each reference records the [version ID](versions.md) of the entity or field used.

## Default dependencies

Speca adds these dependencies automatically.

- Each child depends on its parent.
- Every entity except the definition of `Entity type` depends on its [type definition](../entity-types/definition.md).
