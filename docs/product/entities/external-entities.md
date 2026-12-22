# External entities

An external entity is an item managed outside the [workspace tree](structure.md). An external reference records the entity ID and [version ID](versions.md) used by a workspace entity or another external entity.

## Discovery and persistence

The [integration](operations.md#integrations) for the referring entity’s type discovers external entities. It supplies a stable ID for each entity and resolves its current version from the source.

For each external [dependency](dependencies.md), Speca [stores only the reference in Git](../workspace/configuration.md#shared-and-local-data). The integration retrieves content and rebuilds the external hierarchy from the source as needed. Speca may cache the content locally.

When the workspace reopens, Speca checks [freshness](freshness.md) against the versions the integration resolves. The saved references stay intact, including any [unresolved references](validity.md#graph-constraints).

## Workspace changes

External entities are read-only for users and agents. The [rules for direct edits](../workspace/configuration.md#direct-edits) apply to the referring workspace entity.

An external entity has no brief, freshness status, or agent autonomy setting.
