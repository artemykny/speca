# Default entity types

When you first open a directory without a Git repository, Speca initializes Git with `main` as the initial branch.

For a repository without Speca configuration, setup creates `brief.md` at the root and stores the default entity type configuration in `.speca/`. If `brief.md` already exists, setup stops and reports the conflict.

Agent autonomy for the workspace root defaults to **Ask first**.

Every workspace includes these types. Paths are relative to the repository root.

- `Entity type` represents a type definition and includes all its subtypes. Speca stores these definitions in `entity_types/`.
- `Entity type package` lets you [define and share types together](creation.md).
- `File` represents files, and its `Directory` subtype represents directories. Both apply throughout the repository tree except for the root `brief.md` file and the `entity_types/` subtree.

## Example repository

```text
project/
├── .speca/         # Workspace configuration
├── brief.md        # Root brief
├── entity_types/   # Entity type definitions
├── README.md       # File
└── src/            # Directory
    └── main.js     # File
```
