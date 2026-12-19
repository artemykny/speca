# Workspace design plan

Build on the [Window layout story](../../apps/speca/crates/storyboard/src/stories/window_layout.rs) in [small Storyboard iterations](README.md#design-in-small-iterations). Use one sample project across all screens. Reuse the [component library](../../apps/speca/crates/components/) and [Agentic chat pattern](../../apps/speca/crates/storyboard/src/stories/agentic_chat.rs). Add controls only as needed.

## Proposed roadmap

| Step | Area | Design decisions |
| --- | --- | --- |
| 1 | [Left sidebar](#left-sidebar) | How users switch between Workspace, Plan, Changes and Version control |
| 2 | Entity view | How users read and edit the brief and content, and browse children |
| 3 | Right sidebar | How agent conversations, entity details and dependencies share space |
| 4 | Change planning | How users start a plan, select its scope and answer questions |
| 5 | Change review | How users compare edits, comment inline, request revisions and approve a plan |
| 6 | Change propagation | How users track freshness and progress, identify blocked entities and resolve conflicts |
| 7 | Version control | How users manage branches, commit changes, inspect history and merge branches |

## Left sidebar

Start here because the navigation hierarchy affects every screen. Work through four iterations.

1. Compare a vertical activity bar beside the sidebar with a compact navigation section inside it. The compact option is the initial preference because it leaves more width for content and keeps the window visually quiet.
2. Design workspace and branch selection.
3. Design the entity tree and how opening an entity interacts with tabs and navigation history.
4. Add status indicators, contextual actions and search.
