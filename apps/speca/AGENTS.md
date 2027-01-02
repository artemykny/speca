# GPUI stories

Use the [Storyboard design rules](../../docs/design/AGENTS.md) to choose the section, visual scope and cases of a new story.

## Build the preview

Use the shared [theme](crates/components/src/theme.rs) and [icons](crates/components/src/icon.rs). Implement reusable controls in `crates/components/src/controls/<name>.rs` and export their public types in [controls.rs](crates/components/src/controls.rs).

Put application presentation in the app’s [views](crates/app/src/views/) or [screens](crates/app/src/screens/). Accept display values and child elements directly. Make application callbacks optional and bind them in the app.

## Register a story

Define each story as a `pub(super) const` in `crates/speca-storyboard/src/stories/<name>.rs`. Use a unique sentence-case title. Match the implementation’s module name so **Changed** can associate edits with the story.

### Components

1. Register the component with [`component!`](crates/storyboard/src/component.rs). Declare editable defaults in the story and pass the generated variables to the real constructor and builder methods. Keep sample data and callback behavior in the same file.
2. Add the module name once to its group in the [catalog](crates/speca-storyboard/src/stories/mod.rs). Include direct dependencies after `=>`, as in `toast => [button, spinner]`. Omit example slot contents.

Use [Carousel](crates/speca-storyboard/src/stories/carousel.rs) as a starting point for a builder with a mock callback and a preset. Pass `mock!` to the callback setter to log an event or update an input. Use a listener for interactions that need custom state. Add `.passive()` when there are no actions to inspect.

For a [slot](crates/speca-storyboard/src/stories/card.rs), list compatible component stories by title, default first. Include `"None"` to allow empty content. Supply child overrides by inspector label. The renderer receives an `Option<AnyElement>`. Keep slot references acyclic.

For cases that need a different layout, [call a renderer](crates/speca-storyboard/src/stories/button.rs) with the case inputs.

### Other sections

Declare the module and list its constants in the catalog. Use `.uses(...)` for direct children. Put shared samples and preview functions in [previews](crates/speca-storyboard/src/previews/mod.rs).

- Use `Story::foundation` for foundations and `Story::screen` for screens.
- Use `Story::view` for a single preview or [`view!`](crates/speca-storyboard/src/stories/entity_view.rs) to pair case labels with renderers. Set `.group(...)` on views.
- For a slotted view, add `.composable()`. Follow the [Window layout preview](crates/speca-storyboard/src/previews/window_layout.rs) to choose between a placeholder and a child builder with `host.structure()`.
- Use [`scenario!`](crates/speca-storyboard/src/stories/agentic_chat.rs) to pair each step with its preview and choices. Put the start first and retries after their targets. Each choice points to a zero-based step index.

Storyboard passes the host, window and context before any arguments supplied in a preview call.

## Verify the change

Put preview tests beside the registration. Keep behavior tests and fake services in the [app](crates/app/). [Open Storyboard](../../docs/design/README.md#run-the-native-storyboard) and check affected cases and modes in both themes. Try keyboard focus, scrolling and resizing where applicable.

From `apps/speca`, run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.

Cargo formatting skips modules declared by the catalog macro. Check those files with `rustfmt --edition 2024 --check crates/speca-storyboard/src/stories/*.rs`.

For catalog or comparison changes, run the GPU test in a Git checkout with a working graphics device.

```sh
cargo test -p speca-storyboard --bin storyboard tests::snapshot::startup_checks_both_catalogs -- --ignored
```
