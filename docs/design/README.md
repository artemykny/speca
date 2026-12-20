# Design

- [Workspace design plan](plan.md) proposes the order of design work.
- [Mockups](mockups/) illustrate workspace interactions.

## Design in small iterations

1. Pick one design question. For example, decide where the agent panel belongs before designing its controls.
2. Make the smallest change to the component, view or screen that lets us try the idea. Compare alternatives when the choice is unclear.
3. [Review the change](#review-a-design) together in Storyboard and refine it until we agree on the result. Include images in chat only on request.

## Run the native storyboard

To preview the interface with sample data, run [Storyboard](../../apps/speca/crates/storyboard/) from the repository root.

```sh
cd apps/speca
cargo run -p storyboard
```

Use the left activity bar to browse **Components**, **Views** (parts of a screen), or **Screens**. Select the active icon again to hide or show the story list.

Press `Cmd+K` on macOS or `Ctrl+K` elsewhere to search all sections. Enter opens an exact name match or the first result. Use **Controls** to change the preview and **Actions** to inspect events.

Open **Size** to adjust width and height with sliders or enter pixel values. Clear a field to fill the available space along that axis. **Reset** in this menu restores both dimensions to **Auto**. Storyboard keeps the size when you switch stories.

## Review a design

At startup, Storyboard checks each story against Git `HEAD`. Blue entries indicate edits to a registration, preview or UI module, or a visual difference in at least one case. The scan uses default controls in both themes at 820 × 560 and in the current theme at the selected preview size and display scale.

Choose **Changed** to filter the list. Hover over an entry to see what changed.

Choose **Select** and hover over the preview. Scroll to highlight a parent. Click to copy the component path and Rust source location, then paste them into your message to the agent.

Choose **Compare** to interact with **Before** (the committed version) and **After** (your working tree). In **Split**, drag the divider to reveal more of either side. Each side keeps its own input and action log as you switch views. **Controls** and **Reset** apply to both sides.

After editing code or switching commits, choose **Rebuild** in the sidebar or comparison toolbar. Storyboard recompiles, reopens the current preview or comparison, and checks for changes again. It keeps the selected case, controls and preview size, and clears temporary input and actions.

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
