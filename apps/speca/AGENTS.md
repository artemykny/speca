# GPUI stories

Use the [Storyboard design rules](../../docs/design/AGENTS.md) to choose the section, visual scope and cases of a new story.

## Build the preview

Use the shared [theme](crates/components/src/theme.rs) and [icons](crates/components/src/icon.rs). Implement reusable controls in `crates/components/src/controls/<name>.rs` and export their public types in [controls.rs](crates/components/src/controls.rs).

Put application presentation in the app’s [views](crates/app/src/views/) or [screens](crates/app/src/screens/). Accept display values and child elements directly. Make application callbacks optional and bind them in the app.

Define a preview function in `crates/speca-storyboard/src/previews/<name>.rs` and declare its module in [preview modules](crates/speca-storyboard/src/previews/mod.rs). Read the theme and case from `host`. Share fixed samples and child builders across related previews.

For a view with slots, follow the [Window layout preview](crates/speca-storyboard/src/previews/window_layout.rs). Use `host.structure()` to choose between `placeholder(label, icon, theme)` and the child builder at each slot. Pass the resulting content to the same renderer.

## Register the story

1. In `crates/speca-storyboard/src/stories/<name>.rs`, define a `pub(super) const` with [`Story::foundation`](crates/speca-storyboard/src/stories/foundations.rs), [`Story::component`](crates/speca-storyboard/src/stories/button.rs), [`Story::view`](crates/speca-storyboard/src/stories/window_layout.rs), [`Story::screen`](crates/speca-storyboard/src/stories/workspace.rs) or [`Story::scenario`](crates/speca-storyboard/src/stories/review.rs). Match module names across implementation, preview and registration so **Changed** can associate edits with stories.
2. Give each story a unique sentence-case name. Set `.group(...)` on views and add `.composable()` for views with slots. Declare visual variants with `.cases(...)` in the order used by `host.case()`. For scenarios, use `Scenario::new` to list steps and their choices. Put the start first and retries after the steps they return to.
3. Declare the module and list its constants together with their group in the [registry](crates/speca-storyboard/src/stories/mod.rs). Declare direct children with `.uses(...)`, including children shared by several stories. Keep rendering code out of the registry and registration files.

## Wire component controls

Use `Control::Choice` with a zero-based default index or `Control::Toggle` with a boolean. Read the same label through `host.value` or `host.enabled`. For local control changes, update the value with `host.set`, record the action with `host.log` and call `cx.notify()`. Use `.passive()` for displays without actions.

## Verify the change

Put preview tests beside the registration. Keep behavior tests and fake services in the [app](crates/app/). [Open Storyboard](../../docs/design/README.md#run-the-native-storyboard) and check affected cases and modes in both themes. Try keyboard focus, scrolling and resizing where applicable.

From `apps/speca`, run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.

For catalog or comparison changes, run the GPU test in a Git checkout with a working graphics device.

```sh
cargo test -p speca-storyboard --bin storyboard tests::snapshot::startup_checks_both_catalogs -- --ignored
```
