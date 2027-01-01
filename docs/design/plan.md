# Workspace design plan

- Simplify the design of the [Workspace screen](../../apps/speca/crates/app/src/screens/workspace.rs).
- Create an interactive workflow engine.
- Add several workflows.

## Storyboard refactoring plan

Apply the [Storyboard design rules](AGENTS.md) one change at a time. Preserve the existing appearance and keep unconverted stories available until you [review their replacements](README.md#review-a-design).

### 1. Show an installation error without running setup

- [ ] Move the connection, failure and retry checks from the [setup story tests](../../apps/speca/crates/storyboard/src/tests/workspace_setup.rs) to a test that opens the app's setup UI directly.
- [ ] Let the [catalog](../../apps/speca/crates/storyboard/src/catalog.rs) render a view or screen without constructing a `WorkspaceScreen`. Start with the app's [installation alert](../../apps/speca/crates/app/src/screens/workspace_setup/preview.rs).
- [ ] Add **Views → Workspace setup → Root type picker → Install failed**. Test that the package, failure reason and **Try again** appear before any input and that clicking the button leaves the preview unchanged. Retire the **Install fails** screen case.

### 2. Organize the catalog

- [ ] Promote Foundations from a component group to a section. Check that Colors and Typography remain searchable and appear under **Changed** after a preview edit.
- [ ] Group views under Window, Sidebar, Entity, Agent and Workspace setup. Distinguish **Changes sidebar** from **Changes** in search and comparison.
- [ ] Audit one component family at a time. Start with open dialogs, expanded menus and visible notifications. Remove example workflows such as creating a change to see a confirmation.

### 3. Add Structure / Composed to Window layout

- [ ] Separate the [window layout](../../apps/speca/crates/app/src/views/window_layout.rs) from workspace navigation. Use its left, center and right panes as slots. Keep the activity bar, tabs and sizing rules in the layout.
- [ ] Reuse the [window placeholders](../../apps/speca/crates/storyboard/fixtures/src/window_layout.rs) across views. Add concrete pane content and wire the toggle. Test both modes with sidebars open and closed at wide and compact sizes.
- [ ] Restore the mode after **Rebuild**. Match modes in **Before** and **After** and show when the committed version lacks the requested mode.
- [ ] Extend the [rendering tests](../../apps/speca/crates/storyboard/src/tests.rs) and visual scan to cover both modes. Verify that **Changed** detects an edit confined to either mode and **Select** identifies the visible element.

### 4. Migrate one view at a time

- [ ] Extract folder review, marketplace connection and root type details. Combine the two brief conflict cases if they show the same warning.
- [ ] Extract the entity field editor and field group. Move **Invalid fields** to the affected input or group.
- [ ] Extract the entity header, brief and children. Compose **Entity view** from these parts and the field group. Use it to verify the mode preference carries over from Window layout.
- [ ] Replace the entity kind and Go examples with one representative entity. Keep separate views only for distinct designs such as a source listing or type definition.
- [ ] Convert the workspace tree and search results. Show a fixed query and its matches without opening a file.
- [ ] Show dependency states in the inspector and use its extension slot to test both modes.
- [ ] Convert Changes, Commit and Branches separately. Show unsaved files, branch errors and merge failures in the relevant panel or dialog.
- [ ] Separate review content, comments and refresh status. Show conflicts and blocked approvals in the review.
- [ ] Move package update and propagation states to their respective views. Replace automatic retries with visible progress or failure states.
- [ ] Compose agent chat from a fixed conversation and prompt. Cover empty, working and populated states.

### 5. Assemble a small set of screens

- [ ] **Workspace setup** — show the initial folder review. Move remaining setup behavior tests out of Storyboard.
- [ ] **Entity** — show the same selection in the workspace tree, active tab, document and inspector.
- [ ] **Changes** — show the changes sidebar alongside the selected change.
- [ ] **Review** — show a proposed edit in context if its layout differs enough from Changes to warrant a separate screen.
- [ ] Retire the [Workspace screen scenarios](../../apps/speca/crates/storyboard/src/stories/workspace.rs) once each distinct design has a home.

### 6. Remove the remaining simulations

- [ ] Move any simulations still needed by the [fixture tests](../../apps/speca/crates/storyboard/fixtures/src/tests.rs) into test code.
- [ ] Remove the [workspace example builder](../../apps/speca/crates/storyboard/fixtures/src/examples.rs), shortcut forwarding and unused sample projects from previews. Check that each case resets to its opening state.
- [ ] Update the Storyboard usage guide and registration examples for the migrated catalog. Run the [workspace checks](../../apps/speca/AGENTS.md#verify-the-change).
