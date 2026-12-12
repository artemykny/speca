# Add a GPUI component

1. Check the matching [web component](../design-system/src/components/ui/) and [stories](../design-system/src/stories/) for sizes, variants and interaction states. Use the shared [theme](crates/components/src/theme.rs) and [icons](crates/components/src/icon.rs).
2. Implement the control in `crates/components/src/controls/<name>.rs`. Declare its module and export its public types in [controls.rs](crates/components/src/controls.rs). Keep application data and sample content out of the control.
3. Add `crates/storyboard/src/stories/<name>.rs` following the [tabs example](crates/storyboard/src/stories/tabs.rs). Define a `pub(super) const STORY` with `Story::component` and render the exported control. Use `.passive()` for displays without actions.
4. Declare `mod <name>;` and add `<name>::STORY` to `STORIES` in the [registry](crates/storyboard/src/stories/mod.rs). Give each story a unique name.

## Wire the preview

Use `Control::Choice` with a zero-based default index or `Control::Toggle` with a boolean. Read the same label through `gallery.story.value` or `enabled`. In event handlers, update the value with `set`, record the action with `log` and call `cx.notify()`.

Use [cases](crates/storyboard/src/stories/button.rs) for side-by-side comparisons. The first case owns the controls. Switching cases or resetting the preview restores the defaults.

## Verify the change

From `apps/speca`, run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. [Open the storyboard](../../docs/design/README.md#run-the-native-storyboard) and check the new story in both themes. Try keyboard focus, clicks, disabled states and reset where applicable.
