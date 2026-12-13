# Design

- [Design system](../../apps/design-system/) provides the visual reference for native components.
- [Storyboard](../../apps/speca/crates/storyboard/) previews GPUI components and screens with sample data.
- [Mockups](mockups/): interactive workspace prototypes.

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
