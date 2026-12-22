# Entity and field versions

An entity’s version ID identifies the current revision of its [content](structure.md#content). It changes only when that content changes, including uncommitted edits in the worktree. Changes to dependency references or their recorded versions preserve the entity’s version ID.

Each field in an entity’s brief or content has its own version ID, which changes only when the field changes. Editing a brief field changes only that field’s version ID. Editing a content field changes both the field’s and the entity’s version IDs.

## Version history

Speca extracts committed revisions of workspace entities from Git. Revision IDs are distinct from commit hashes. Each workspace entity’s history retains at least the ID of every revision.
