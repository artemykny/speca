# GPUI stories

Follow the [Storyboard design rules](../../docs/design/AGENTS.md) when adding or changing stories, previews or catalog tools.

Use the shared [theme](crates/components/src/theme.rs) and [icons](crates/components/src/icon.rs). Keep `crates/storyboard/src/stories/` for registration only.

## Build the preview

For a reusable component, implement the control in `crates/components/src/controls/<name>.rs` and export its public types in [controls.rs](crates/components/src/controls.rs). Keep application data and sample content out of the control. Render the [preview](crates/storyboard/fixtures/src/previews/tabs.rs) in `crates/storyboard/fixtures/src/previews/<name>.rs` and declare its module in [previews.rs](crates/storyboard/fixtures/src/previews.rs).

Implement [views](crates/app/src/views/) and [screens](crates/app/src/screens/) in the app. Keep sample data and variants in the [fixtures crate](crates/storyboard/fixtures/src/).

## Register the story

1. Define a `pub(super) const STORY` in `crates/storyboard/src/stories/<name>.rs`. Match the implementation's module name and give the story a unique name. Use [`Story::component`](crates/storyboard/src/stories/tabs.rs), [`Story::view`](crates/storyboard/src/stories/agentic_chat.rs) or [`Story::screen`](crates/storyboard/src/stories/workspace.rs).
2. Declare `mod <name>;` and add `<name>::STORY` to `STORIES` in the [registry](crates/storyboard/src/stories/mod.rs).

## Wire component controls

Use `Control::Choice` with a zero-based default index or `Control::Toggle` with a boolean. Read the same label through `host.value` or `host.enabled`. For local control changes, update the value with `host.set`, record the action with `host.log` and call `cx.notify()`. Use `.passive()` for displays without actions.

Use [cases](crates/storyboard/src/stories/button.rs) to show variants. Only the first case shows controls. Switching cases or resetting the preview restores the defaults.

## Verify the change

From `apps/speca`, run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. [Open the storyboard](../../docs/design/README.md#run-the-native-storyboard) and check the new story in both themes. Try keyboard focus, clicks, disabled states and reset where applicable.
