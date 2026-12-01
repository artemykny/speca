# Entity structure

An entity represents something in a workspace, such as a feature or a spec. It has metadata, a brief, content, and children, with a structure defined by its [type](../entity-types/definition.md).

An entity is invalid if its structure does not match its type definition or any of its dependencies violates a [graph constraint](dependencies.md#graph-constraints).

## Identity and metadata

Every entity has:

- A [version ID](#version-id).
- [Dependencies](dependencies.md).
- **Agent autonomy** — **Ask first** or **Act independently**, inherited from the parent unless the user chooses a setting for the entity.

## Version ID

An entity’s version ID changes only when its own content changes, including edits still in the worktree. Updating dependency references or their recorded versions preserves the entity’s version ID.

Each brief or content field has its own version ID, which changes only when that field changes.

Speca extracts committed revisions from Git. Revision IDs are distinct from commit hashes. Each entity’s version history retains at least the ID of every revision.

## Brief

A brief describes what the parent expects the entity to cover. It can contain multiple fields. The entity and its parent can read the brief.

The user and the parent entity's agent can edit a child's brief. The user and the root agent can edit the workspace's root brief.

For example, a spec's brief might have an `intent` field: “Check what happens when the invitee already belongs to the group.”

## Content

Content is the information an entity stores, organized into fields. See the [example type definitions](../entity-types/definition.md#examples).

## Children

Children are entities contained in another entity. Renaming a child or moving it to another parent preserves its identity, version history, and incoming references.

An application might contain `design`, `frontend`, and `backend` entities for its design, frontend code, and backend code.
