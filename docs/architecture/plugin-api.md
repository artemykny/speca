# Plugin API

In the proposed version 1 API, a plugin implements operations, renders a view, or does both. A package manifest binds each plugin to an entity type or one of its variants.

## Package manifest

Place `speca.json` at the package root. Here a `Part` is either a plate or a rod. Only plates have a Rust drawing and a JavaScript inspector. Both entry files sit next to the manifest.

```json
{
  "format": 1,
  "id": "workshop",
  "dependencies": {},
  "types": {
    "part": {
      "name": "Part",
      "sum": {
        "plate": {
          "brief": {},
          "content": {
            "width": { "name": "Width", "type": "number", "min": 70, "max": 180 },
            "depth": { "name": "Depth", "type": "number", "min": 70, "max": 180 }
          },
          "children": {},
          "plugins": {
            "drawing": {
              "runtime": "wasm",
              "entry": "drawing.wasm",
              "view": "Drawing",
              "read": ["content.width", "content.depth"],
              "operations": {
                "rotate": { "kind": "edit", "args": {}, "write": ["width", "depth"] }
              }
            },
            "inspector": {
              "runtime": "javascript",
              "entry": "inspector.js",
              "view": "Properties",
              "read": ["content.width"],
              "operations": {
                "resize": {
                  "kind": "edit",
                  "args": { "width": { "sum": { "by": "number", "to": "number" } } },
                  "write": ["width"]
                }
              }
            }
          }
        },
        "rod": {
          "brief": {},
          "content": { "length": { "name": "Length", "type": "number" } },
          "children": {}
        }
      }
    }
  }
}
```

Use UTF-8 JSON. Require `format: 1`, `id`, `dependencies` and a nonempty `types` map. Reject duplicate keys, unknown properties, missing required values and unsupported formats.

### Names and type references

Package IDs, variant tags and keys for types, fields, child slots, plugins, operations and arguments match `[a-z][a-z0-9_]{0,63}`. Compare IDs exactly. Keep keys stable when editing display names. Reserve the `speca` package for [built-in types](../product/entity-types/default-types.md) and the `speca` operation prefix for host methods.

Use `package/type` to reference a type. Identify a plugin binding by `package/type/plugin` for a product or `package/type#variant/plugin` for a sum. The entity API addresses an operation by `plugin.operation` within the active binding set. Only the local operation name crosses the plugin boundary. Reject collisions with another binding or a host operation.

`dependencies` maps each referenced external package ID to its directory relative to the source repository root. A local package may use `null` to reference an installed package by ID. Omit built-ins and the package itself. Resolve all references against the [package dependency rules](../product/entity-types/packages.md#package-dependencies).

### Entity types

Each type has a display `name` and exactly one of two shapes.

- A **product** has a `product` object. All its fields and child slots belong to the same entity.
- A **sum** has a nonempty `sum` map from tags to product objects. An instance selects exactly one tag. Only that product defines its fields, child slots, views and operations.

Each product requires `brief` and `content` field maps and a `children` map. Its `plugins` map defaults to `{}`. A type with just the `rod` structure above would put that object directly under `product`.

A field requires `name` and `type`. The boolean `optional` defaults to `false`. Number fields may specify inclusive `min` and `max` bounds.

Each child slot declares `kind` and a nonempty `types` array of allowed type references. A `named` slot accepts at most one child with the slot’s name. A `collection` accepts zero or more children. Record the slot on each parent-child relationship, since two collections can accept the same type. A slot accepting `workshop/part` accepts either variant.

### Value types

Use the same recursive type expressions for fields, operation arguments and query results. The [type editor](../product/entity-types/fields.md#field-types-in-the-ui) exposes a subset of this grammar. In the table, `T` stands for any value type.

| Type | Encoding |
| --- | --- |
| Scalar | `"string"`, `"markdown"`, `"number"` or `"boolean"` |
| Selection | `{"selection":["draft","approved"]}` with distinct options |
| Entity | `{"entity":"workshop/part"}` |
| Array or string-keyed map | `{"array":T}` or `{"map":T}` |
| Product | `{"product":{"x":"number","y":"number"}}` requires exactly the named members |
| Sum | `{"sum":{"center":{"product":{}},"offset":T}}` declares a nonempty map of alternatives. Use an empty product for a case with no data. |

### Plugin bindings

Each binding requires `runtime`, `entry`, `read` and `operations`. The entry names one package-relative file. The `wasm` runtime takes a WebAssembly component. The `javascript` runtime takes one bundled script. An optional `view` string names one mountable presentation. A binding without a view must provide operations.

`read` is an array of distinct selectors. Each selector requests one brief or content field (`brief.intent` or `content.width`), descendant metadata (`tree`), or the last report of a tool in this binding (`report.test`). Reject unknown selectors. An empty set permits only the entity ID, type, variant and versions.

Each operation declares a `kind` and an `args` map. Require every argument and reject extras.

| `kind` | Additional declaration | Successful result |
| --- | --- | --- |
| `query` | `returns` gives a value type | `Result` of that type |
| `edit` | `write` lists distinct content field keys. Each key `k` requires `content.k` in `read`. | `Edit` with replacements for zero or more listed fields |
| `tool` | `adapter` names a registered host integration | A host-generated `Report` |

For the [code directory](../specification/entity-types/type-definition.md#define-custom-behavior-in-javascript), use a collection accepting `speca/directory` and `speca/file`. Declare `"test":{"kind":"tool","adapter":"code.test","args":{}}`. Bind `build` to `code.build` the same way. Request `tree`, `report.test` and `report.build` to render the file tree and both outputs. These two adapters take no arguments.

## Messages

The following TypeScript notation describes the JSON payloads for both languages. Keep IDs and versions as opaque strings. Reject duplicate keys before decoding into maps. Check exact member sets and tags at runtime, including in nested values.

```ts
type Value =
  | "Empty" | { Text: string } | { Number: number } | { Boolean: boolean }
  | { Entity: string } | { Array: Value[] } | { Map: [string, Value][] }
  | { Product: Values } | { Sum: Values }

type Values = Record<string, Value>
type Fields = Record<string, { version: string, value: Value } | null>
type Child = {
  id: string, parent: string, slot: string | null, name: string,
  type_id: string, variant: string | null
}
type Report = { passed: boolean, output: string, truncated: boolean }

type Snapshot = {
  id: string, type_id: string, variant: string | null, version: string, revision: string,
  brief: Fields, content: Fields, tree: Child[], reports: Record<string, Report>
}

type Reply = { Result: Value } | { Edit: Values } | { Reject: string }
type Receipt =
  | "Applied" | "Unchanged" | "Proposed" | { Result: Value }
  | { Tool: Report } | { Error: { code: ErrorCode, message: string } }
```

- Use `Text` for strings, Markdown and selection values. Accept finite numbers and require integers to be within JavaScript’s safe range. Encode maps as pairs with unique keys so arbitrary user keys cannot be mistaken for bridge references.
- Each `Value`, `Reply` or `Receipt` selects one variant. Inside `Sum`, require exactly one declared key and validate its payload recursively. For `resize`, `{"Sum":{"by":{"Number":10}}}` adds 10 and `{"Sum":{"to":{"Number":140}}}` sets the width to 140. A field replacement supplies the entire value, including any nested tag.
- `Entity` carries an ID. Check visibility and type on input and output, even inside containers. The value neither grants access nor creates a [versioned dependency](../product/entities/dependencies.md). A dangling ID makes the field invalid. Keep it available for repair in the host.
- `variant` is `null` for a product and the selected tag for a sum. For example, a plate has `type_id: "workshop/part"` and `variant: "plate"`. Only the host can [switch the entity variant](plugin-system.md#entity-variants).
- In `Fields`, an absent key is outside the projection. A selected but [unset field](../product/entity-types/fields.md#field-changes) has a `null` entry. A field explicitly set to null has a version and the value `"Empty"`. Only optional fields accept `"Empty"`. Omitting a key from `Edit` leaves the field untouched.
- `version` is the [content version](../product/entities/versions.md). `revision` identifies the host snapshot used for [concurrency checks](plugin-system.md#operation-dispatch). The host supplies both.
- `tree` lists visible descendants in parent-before-child order, starting with children of `id`. Use `slot: null` only for parents without a slot schema, such as a built-in directory. `reports` is keyed by local operation name. Omit missing reports. Send empty collections for unrequested sections.

## Calls

Define the records and variants as `#[data]` types in the shared Rust protocol crate. Use `HashMap<String, Value>` for `Values`. These are the two root interfaces.

```rust
use embedded_gpui::{Ref, data, interface, surface::SurfaceApi};
use gpui::Context;

#[data]
pub struct Description {
    pub api: String,
    pub operations: Vec<String>,
}

#[interface]
pub trait Guest {
    fn describe(&mut self, cx: &mut Context<Self>) -> Description;
    fn run(
        &mut self,
        operation: String,
        args: Values,
        snapshot: Snapshot,
        cx: &mut Context<Self>,
    ) -> Reply;
    fn mount(&mut self, surface: Ref<SurfaceApi>, snapshot: Snapshot, cx: &mut Context<Self>);
    fn changed(&mut self, snapshot: Snapshot, cx: &mut Context<Self>);
}

#[interface]
pub trait Host {
    async fn invoke(
        &mut self,
        operation: String,
        args: Values,
        revision: String,
        cx: &mut Context<Self>,
    ) -> Receipt;
}
```

- `describe` returns `"speca.entity/1"` and exactly the local `query` and `edit` keys. A breaking protocol change requires a new API identifier. A change to the manifest grammar requires a new `format`.
- `run` computes a query or edit. Return `Reject` with a reason when the operation cannot proceed.
- A binding with a view implements `mount` to attach one surface and `changed` to replace its snapshot.
- A mounted view calls `invoke` with its local operation, arguments and the revision captured by the displayed control. Call it during the [input turn](plugin-system.md#view-input). The receipt arrives asynchronously. A closed connection can prevent its delivery.

In Rust, register an `embedded_gpui::Plugin` with `register_plugin!`. Install the `#[shared]` implementation of `Guest` with `share_root`, attach the drawing with `open_view` and call `root::<Host>().invoke(...)` from its event handlers. The [lab’s Rust guest](../../prototyping/plugin-lab/plugins/plate/src/lib.rs) shows the bridge setup. The host implements the asynchronous method by returning `gpui::Task<anyhow::Result<Receipt>>`.

### JavaScript example

Generate declarations from the Rust schemas and specialize the field, argument and result types for each binding. Adapt the bridge’s positional declarations to the JavaScript runtime. Omit `cx`, group named arguments into one object, and map `()` to `null`. Guest handlers can return a value or a promise. Declare `host.invoke` as returning `Promise<Receipt>`. Give `plugin.openView` an opaque surface parameter and a view with a `render` method.

In `inspector.js`, the click handler requests a relative change. A caller of the same backend can also supply an absolute width.

```js
/** @type {ReturnType<typeof plugin.openView>} */
let view

plugin.root = {
  describe() {
    return { api: "speca.entity/1", operations: ["resize"] }
  },
  run({ operation, args, snapshot }) {
    if (operation !== "resize") return { Reject: "Unknown operation." }
    const change = args.width.Sum
    if ("to" in change) return { Edit: { width: change.to } }
    const width = snapshot.content.width?.value.Number
    if (width === undefined) return { Reject: "Set a width first." }
    return { Edit: { width: { Number: width + change.by.Number } } }
  },
  mount({ surface, snapshot }) {
    view = plugin.openView(surface)
    return this.changed({ snapshot })
  },
  changed({ snapshot }) {
    const width = snapshot.content.width?.value.Number
    view.render(div({
      on_click: () => host.invoke({
        operation: "resize",
        args: { width: { Sum: { by: { Number: 10 } } } },
        revision: snapshot.revision
      })
    }, text(`Width ${width ?? "unset"} mm (+10)`)))
    return null
  }
}
```

## Failures

Use the same error codes for host diagnostics and failed receipts. Include a short plain-text explanation. A failed test suite is a completed `Tool` result with `passed: false`.

```ts
type ErrorCode =
  | "invalid_package"   // Invalid manifest or artifact
  | "incompatible"      // Unsupported format, bridge or API
  | "unavailable"       // Missing or disabled provider
  | "unknown_operation" // Unregistered operation on a visible type
  | "denied"            // Insufficient rights or missing consent
  | "invalid_arguments" // Input fails the declared schema
  | "rejected"          // Guest declines the request
  | "invalid_reply"     // Malformed response or wrong result variant
  | "invalid_edit"      // Unauthorized field or failed domain check
  | "stale"             // Observed revision no longer matches the target
  | "cancelled"         // Caller or session stopped the request
  | "limit"             // Resource budget exceeded
  | "timeout"           // Deadline expired
  | "guest_failed"      // Guest exception or trap
  | "tool_failed"       // Adapter failure
  | "storage_failed"    // Persistence failure
```
