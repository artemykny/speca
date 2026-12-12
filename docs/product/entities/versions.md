# Entity and field versions

An entity’s version ID changes only when its own [content](structure.md#content) changes, including uncommitted edits in the worktree. Changes to dependency references or their recorded versions preserve the entity’s version ID.

Each field in an entity’s brief or content has its own version ID. That ID changes only when the field changes.

## Version history

Speca extracts committed revisions from Git. Revision IDs are distinct from commit hashes. Each entity’s history retains at least the ID of every revision.
