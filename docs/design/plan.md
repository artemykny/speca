# Workspace design plan

Build on the [Workspace screen](../../apps/speca/crates/storyboard/src/stories/workspace_screen.rs) in [small Storyboard iterations](README.md#design-in-small-iterations). Use one sample project across all screens. Reuse the [component library](../../apps/speca/crates/components/) and [Agentic chat pattern](../../apps/speca/crates/storyboard/src/stories/agentic_chat.rs). Add controls only as needed.

## Remaining design work

| Step | Area | Design decisions |
| --- | --- | --- |
| 1 | Workspace navigation | Where users switch workspaces and search for entities |
| 2 | Change planning | How users start a plan, select its scope and answer questions |
| 3 | Change review | How users compare edits, comment inline, request revisions and approve a plan |
| 4 | Change propagation | How users review refresh results and resolve conflicts |
| 5 | Version control | How users manage and merge branches |
