# Entity structure

An entity is an item in the workspace tree. Its structure has four parts.

- [Identity and metadata](#identity-and-metadata) — how Speca tracks the entity and its current state.
- [Brief](#brief) — what the entity should cover.
- [Content](#content) — the information the entity stores in named fields.
- [Children](#children) — the entities it contains directly.

## Identity and metadata

An entity keeps its identity across revisions. Speca tracks the following metadata for each entity.

- The [type](../entity-types/definition.md) is fixed at creation. It determines which fields and children the entity can have.
- The [version ID](versions.md) identifies the current revision of the entity’s content.
- [Dependencies](dependencies.md) identify the entities and content fields the entity relies on.
- [Agent autonomy](agent-autonomy.md) governs when the agent needs user approval.

## Brief

The brief can span multiple fields. [Brief permissions](brief.md#permissions) determine who can read and edit them. Editing a brief field changes only that field’s version ID.

## Content

An entity type can omit content fields entirely. When a content field changes, both the field and the entity get new version IDs. Other fields keep their version IDs.

## Children

The entity that contains a child is its parent. Moving a child replaces the old parent with the new one in the child’s [default dependencies](dependencies.md#default-dependencies).

Renaming a child or moving it to another parent preserves its identity and version history. References to the child and its content fields still resolve.
