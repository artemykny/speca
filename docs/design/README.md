# Design

- [Storyboard design rules](AGENTS.md) guide the choice of stories and cases.
- [Mockups](mockups/) illustrate workspace interactions.

## Design in small iterations

1. Pick one design question. For example, decide where the agent panel belongs before designing its controls.
2. Make the smallest change to the component, view or screen that lets us try the idea. Compare alternatives when the choice is unclear.
3. [Review the change](#review-a-design) together in Storyboard and refine it until we agree on the result. Include images in chat only on request.

## Run the native storyboard

To preview the interface with sample data, run [Speca Storyboard](../../apps/speca/crates/speca-storyboard/) from the repository root.

```sh
cd apps/speca
cargo run -p speca-storyboard
```

Choose a section in the activity bar. Select its icon again to hide or show the story list. Expand a story to see the parts used only by that story in the same section. Shared parts stay at the top level of their group.

Press `Cmd+K` on macOS or `Ctrl+K` elsewhere to search all sections. Enter opens an exact name match or the first result.

Select a case above the preview. When the tabs don’t fit, choose from the menu. Switching cases or choosing **Reset** restores the sample. On the first case of a component, open **Controls** to edit its properties. For a slot such as **Card → Action**, choose a component and edit its indented properties. Switching back to a previous choice restores its edits. **Actions** shows local events and identifies the slot that emitted each one.

Views with slots open in **Composed** mode. Choose **Structure** to identify the slots and see how much space they occupy. Storyboard remembers the mode across compatible views. Use the theme button to switch between light and dark.

Open **Size** to adjust width and height with sliders or enter pixel values. Clear a field to fill the available space along that axis. **Reset** in this menu restores both dimensions to **Auto**. Storyboard keeps the size when you switch stories.

### Explore a scenario

Open **Scenarios** and choose a task. In the column to the right of the preview, pick an action or outcome under **Next steps**. Use **Back** to retrace your path or **Restart** to start over.

Choose **Map** to see all branches. The filled step marks your position. Blue lines trace the path you took. Select a step to open its preview, or keep choosing outcomes to follow the path on the map.

## Review a design

At startup, Storyboard checks each story against Git `HEAD`. Blue entries indicate edits to a registration, preview or UI module, or a visual difference in any case or composition mode. The scan uses default controls in both themes at 820 × 560 and in the current theme at the selected preview size and display scale.

Choose **Changed** to filter the list. Hover over an entry to see what changed.

Choose **Select** and hover over the preview. Scroll to highlight a parent. Click to copy the catalog path, case, mode, element and Rust source location, then paste them into your message to the agent.

Choose **Compare** to inspect **Before** (the committed version) and **After** (your working tree). If the selected story, case or mode is missing from the commit, only the working tree appears. In **Split**, drag the divider to reveal more of either side. Each side keeps its own input and action log as you switch views. **Controls** and **Reset** apply to both sides.

After editing code or switching commits, choose **Rebuild** in the sidebar or comparison toolbar. Storyboard recompiles, reopens the current preview or comparison, and checks for changes again. It keeps the case, scenario history, composition mode, theme, controls and preview size. It clears temporary input and actions.

Press Esc to exit either tool.

## Run a prototype

- [Shiftbook](../../prototyping/shiftbook/) pairs a source editor with entity details and agent chat.
- [Spec Review](../../prototyping/spec-review/) lets you annotate acceptance scenarios. Run `npm ci` and `npm run dev` in its directory.

### Test Rust and JavaScript plugins

Start the [plugin lab](../../prototyping/plugin-lab/) from the repository root.

```sh
rustup target add wasm32-wasip2
./prototyping/plugin-lab/run
```

Change the width in the [JavaScript inspector](../../prototyping/plugin-lab/plugins/inspector/index.js) and check the [Rust drawing](../../prototyping/plugin-lab/plugins/plate/src/drawing.rs). Toggle the center bore and watch the volume change. **Operations** calls the same backends directly.

Choose **Reload plugins** after editing JavaScript. For Rust, run `./prototyping/plugin-lab/run build` first. Reloading preserves the plate and undo history until you close the app.

Run `./prototyping/plugin-lab/run test` to exercise both plugins without opening a window.
