# Plugins

Entity type plugins are [Rust](../../product/entity-types/definition.md#defining-a-type) extensions built with [GPUI](https://gpui.rs/), a native UI framework. A view’s `render` method builds a tree of elements from its current state. GPUI lays out the elements, draws them on the GPU, and routes input to their event handlers.

Speca gives each plugin view a *surface* within the app window and sets its size and position. The plugin controls the layout and interactions inside it.

- [Extension points](extension-points.md) — UI and backend responsibilities.
