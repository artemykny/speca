# Entity operations

Agents use the Speca entity API to work with workspace entities.

## Default operations

Every workspace entity must implement the following operations.

- Inspect its type.
- Inspect its current version ID.
- Inspect the version ID of any content field.
- List its [version history](versions.md#version-history).
- List supported operations.
- Read its content.
- Read or set briefs and inspect their field version IDs as [brief permissions](brief.md#permissions) allow.
- List, create, rename, and [delete](deletion.md) its own children.
- Open a referenced entity.
- List dependencies and their recorded version IDs.
- Add or remove [dependency references](dependencies.md) for itself or a child.

Additional operations depend on the [entity type](../entity-types/definition.md). A child’s content is edited through the child’s own operations.

## Integrations

Integrations carry out API operations using the underlying tools and services. They can expose any operation.

A code integration can expose operations such as these.

- Run tests.
- Run the npm `build` script.
- Format source files.
- Generate code from a schema.

### Example mappings

- A code integration maps a code entity to a tree of directories and files.
- An AutoCAD integration maps a drawing entity to a `.dwg` file in the repository.
