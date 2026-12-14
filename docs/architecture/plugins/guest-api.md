# Guest API

Speca routes requests to the plugin whose [manifest](package-manifest.md#package-fields) declares the [target entity’s](../../product/entities/structure.md#identity-and-metadata) type.

## View and entity snapshot

```rust
/// The area Speca assigns to the view in the app window.
struct Surface;

/// A handle to the host for one caller, target entity, and branch.
struct HostRef;

/// The entity data the caller can read.
struct EntityData;

/// The target entity at the time of the request.
struct Snapshot {
    entity_id: EntityId,
    type_id: TypeId,
    data: EntityData,
}

/// Identifies one mounted view.
struct ViewId;
```

## Operation request and output

```rust
/// An argument or return value matching the operation's signature.
struct Value;

/// A request to run an operation declared for the target entity's type.
struct Call {
    operation: String,
    /// Keys must match the argument names in the signature.
    arguments: Map<String, Value>,
}

/// An edit the plugin submits to Speca for validation.
struct ProposedChange;

struct Output {
    value: Value,
    changes: Vec<ProposedChange>,
}
```

## Guest methods

The plugin calls the [host API](host-api.md#host-methods) through `host`.

```rust
/// The plugin implements `Guest` for all entity types in the package.
trait Guest {
    /// Open the named view for `state.type_id` on the supplied surface.
    /// Return a distinct ID for each mount.
    fn mount(
        &self,
        view_name: &str,
        surface: Surface,
        host: HostRef,
        state: Snapshot,
    ) -> Result<ViewId>;

    /// Replace the view's snapshot. Speca calls this for each affected
    /// view when the entity changes on its branch.
    fn changed(&self, view: ViewId, state: Snapshot);

    /// Resolve the operation by `state.type_id` and run it on `state.entity_id`.
    /// An agent can start a process this way without opening a view.
    async fn call(&self, host: HostRef, state: Snapshot, request: Call) -> Result<Output>;
}
```
