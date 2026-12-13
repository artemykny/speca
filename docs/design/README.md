# Design

- [Storyboard](../../apps/speca/crates/storyboard/) previews GPUI components and screens with sample data.
- [Mockups](mockups/) illustrate workspace interactions.

## Run the native storyboard

From the repository root, run

```sh
cd apps/speca
cargo run -p storyboard
```

Press `Cmd+K` on macOS or `Ctrl+K` elsewhere to find a story. Press Enter to open the first match. Use **Controls** to change the preview and **Actions** to inspect events.

## Review a design

Choose **Select** and hover over the preview. Scroll to highlight a parent. Click to copy the component path and Rust source location, then paste them into your message to the agent.

Choose **Compare** on any story. Drag the divider between **Before** (Git `HEAD`) and **After** (your working tree), or choose either view. Storyboard refreshes the comparison when source files change. Both views use the same case, theme and controls. Text input and focus reset in the snapshots.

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
