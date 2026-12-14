# Plugins

A plugin is an [entity type package](../../product/entity-types/packages.md).

Plugin authors build custom views with [Rust](../../product/entity-types/definition.md#defining-a-type) and [GPUI](https://gpui.rs/), a native UI framework. A view’s `render` method builds a tree of elements from its current state. GPUI lays out the elements, draws them on the GPU, and routes input to their event handlers.

Speca sets the size and position of each view’s surface. The plugin controls the layout and interactions inside it.

The references use Rust pseudocode. A declaration like `struct Name;` leaves the representation open. `Map<K, V>` maps keys to values, and `Result<T>` holds a value or an error.

- [Extension points](extension-points.md) — UI and backend responsibilities.
- [Package manifest](package-manifest.md) — entity types, views, and operation signatures.
- [Guest API](guest-api.md) — calls from Speca to the plugin.
- [Host API](host-api.md) — entity operations, processes, and filesystem access.
