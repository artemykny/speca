# Entity structure

A workspace entity is an item in the workspace tree. Its structure has four parts.

- [Identity and metadata](#identity-and-metadata) — how Speca tracks the entity and its current state.
- [Brief](brief.md) — what the entity should cover.
- [Content](#content) — the information the entity stores in named fields.
- [Children](#children) — the entities it contains directly.

## Identity and metadata

An entity keeps its identity across revisions. Speca tracks the following metadata for each entity.

- Its [type](../entity-types/definition.md), fixed at creation.
- Its current [version ID](versions.md).
- Its [dependencies](dependencies.md).
- Its [agent autonomy](agent-autonomy.md).

## Content

An entity type can omit content fields entirely.

## Children

The entity that contains a child is its parent. Moving a child in Speca replaces the old parent with the new one in the child’s [default dependencies](dependencies.md#default-dependencies).

Renaming a child or moving it to another parent in Speca preserves its identity and version history. References to the child and its content fields still resolve.

When Speca detects a [move or rename outside the app](../version-control/git-operations.md#external-changes), it treats the old entity as deleted and assigns a new ID to its replacement. References to the old entity and its fields remain [unresolved](validity.md#graph-constraints).
