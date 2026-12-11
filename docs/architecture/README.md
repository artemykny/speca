# Architecture

Speca is a desktop application for local workspaces. Its Rust frontend and backend run in one process.

GPUI views call methods directly on shared application models. The models use domain logic to decide which changes are valid and infrastructure to read and write data.

```text
Speca
├── Views
│   ├── Workspace
│   ├── Entity tree
│   ├── Editor
│   ├── Agent panel
│   └── Review panel
├── Application models (GPUI entities)
│   └── WorkspaceModel
│       ├── GitStore
│       ├── EntityTypeStore
│       └── BranchSession (one per active branch)
│           ├── EntityStore
│           ├── BufferStore
│           ├── AgentStore
│           └── ChangeStore
├── Domain logic (plain Rust)
│   ├── Entity and field versions
│   ├── Dependency graph
│   ├── Validation
│   └── Propagation order
└── Infrastructure
    ├── Filesystem
    ├── Git
    ├── Local storage
    └── Agent engine
```

- [Application structure](application-structure.md) explains who owns state and coordinates operations.
- [Data flow](data-flow.md) traces a refresh from a user action to a pending review.
- [Integration boundaries](integrations.md) covers workspace data, agents, and entity type packages.
- [Technology stack](technology-stack.md) covers the language, build system, and UI framework.
