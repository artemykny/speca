# Plugin system

Speca runs each plugin as a WebAssembly guest. In the proposed [version 1 API](plugin-api.md), the guest receives a snapshot and returns a result or proposed field replacements. Views and agents submit operations through the same `BranchSession`, which decides what to apply.

## Runtime and dependencies

Use two crates under `apps/speca/crates/`. `plugin-protocol` defines the shared messages and interfaces, replacing the [prototype’s plate protocol](../../prototyping/plugin-lab/protocol/src/lib.rs). `plugin-bridge` adapts `embedded_gpui` to native GPUI and the [Wasmtime sandbox](https://docs.wasmtime.dev/security.html). Translate between protocol values and domain types in the application models.

The [desktop application](../../apps/speca/Cargo.toml) uses GPUI 0.3. The [plugin lab](../../prototyping/plugin-lab/Cargo.toml) uses a Git build of GPUI 0.2.2. Port the experimental bridge to the application’s GPUI revision so both sides of each native call use the same Rust types. Pin the bridge, GPUI and guest SDK together. Build the runtime and a reference guest against the same component interface in CI.

| Author supplies | Host loads |
| --- | --- |
| Rust compiled as a `cdylib` for `wasm32-wasip2` | The verified component implementing the bridge’s `gpui:embedded/plugin` world |
| Bundled JavaScript source | A Speca-built [QuickJS component](../../prototyping/plugin-lab/js-runtime/src/lib.rs), followed by one `JsRuntimeApi.load(source)` call |

Use [background execution](data-flow.md#background-execution) for package I/O, compilation and Wasm execution. On the foreground thread, issue GPUI remote calls and apply owned results to the original session. Never block a frame waiting for a worker.

## Package resolution

`EntityTypeStore` discovers local manifests at `entity_types/<package>/speca.json` and installed packages in `.speca/packages.json`. Index by worktree and package ID. For [inactive branches](application-structure.md#workspace), read Git objects and use the host’s schema renderer. Inspection starts no guests.

On [installation or reinstall](../product/entity-types/packages.md#installation), stage the complete dependency graph before replacing the registry.

1. Resolve the remote revision once. Traverse dependencies at that commit, visiting each combination of source, commit and directory once. Check that each manifest ID matches the request. Reject conflicting origins for the same ID. Revalidate every dependent of a shared package against its proposed revision.
2. Read Git blobs directly. For local files, walk from an open directory handle without following links. Reject absolute paths, empty components, `.`, `..`, symlinks, submodules and nonregular entries. Copy bounded bytes to an immutable cache. Never run package build scripts, Git hooks or checkout filters.
3. Collect definitions, then validate schemas and bindings without executing code. Resolve references in child slots, nested value types and operation signatures across every variant. Check that declared dependencies match actual references.
4. Compare schemas by stable key. Stage the [field changes](../product/entity-types/fields.md#field-changes), confirmations and reference cleanup for affected instances. Run [type removal checks](../product/entity-types/definition.md#removing-a-type). Reject a change that would reinterpret existing data without a migration, including switching a populated type between product and sum or removing a selected tag at any depth.
5. Recheck the worktree and registry revisions after confirmation. Commit the installation records, data and reference edits as one recoverable change. Publish the new registry only after commit.

Keep a recovery journal outside the repository with the original and staged files and a durable commit marker. On failure or restart, roll back uncommitted replacements before opening the registry. If a file matches neither recorded version, preserve it and report a conflict.

The installation file is a JSON object keyed by package ID. Each value contains `repository` (credential-free URL), `path` (package directory), `commit` (full Git object ID) and `digest` (lowercase hexadecimal SHA-256). To compute a package digest, hash the manifest and distinct declared entries in bytewise path order. For each file, hash the package-relative UTF-8 path and raw file bytes, each prefixed with its byte length as an unsigned 64-bit big-endian integer.

Treat repository records as untrusted. On reopen, verify the source, path, commit and digest of every installed package against the resolved graph. Fetch a missing commit only from a user-authorized source. Never execute from a mutable path. When files or records change externally, suspend affected bindings and their dependents. Revalidate before loading. Leave destructive migrations pending until the host can run the same checks as an install.

If a binding fails, keep authorized host operations and unaffected bindings available. If the schema itself cannot be read, preserve the data and block writes that require it.

## Entity variants

Resolve a [sum type](plugin-api.md#entity-types) to its selected product before looking up an operation or mounting a view. Require the tag at creation and persist it as part of the entity’s content. Scope field identities and plugin bindings to that tag. If a tag is missing or unknown, keep the original data for repair and disable dispatch. Never infer a variant from matching fields.

Use a host transaction to change variants. Take the destination tag, complete brief and content, and a mapping of current child IDs to destination slots. Check the caller’s rights to replace the brief and content. Require each child to fit exactly once. The parent must move or delete incompatible children through the usual operations before switching. Apply [deletion checks](../product/entities/deletion.md) to outgoing content fields and their references.

Validate the new product and recheck all affected revisions after confirmation. Commit the tag, fields, slot assignments and reference edits together. Keep the entity ID and type ID and advance the content version. Invalidate the outgoing bindings only for this entity. A failed transition leaves the original product intact.

## Permissions

Treat local packages, marketplace packages, their dependencies and their output as untrusted. Bindings start disabled. Only the user can authorize a binding in the trusted host. Show its source, type, requested reads, writable fields and tool adapters before granting access.

Store grants outside the repository in local application storage. Key each grant by workspace identity, source, binding ID and the set of package IDs and digests for the binding and its transitive dependencies. Compute local digests the same way as installed ones. Record the approved reads, operations and writes. Dependencies inherit no authority. Revoke active instances when consent is withdrawn or any part of the key changes.

For each request, intersect the manifest, the local grant, the caller’s entity permissions and the current operation mode. Require the binding’s reads and the requested operation’s full write set before exposing data. Recheck on snapshot delivery and before accepting a result.

| Boundary | Host enforcement |
| --- | --- |
| Input | Project only declared data from the target entity. Enforce [brief permissions](../product/entities/brief.md#permissions). Omit inaccessible subtrees. |
| Guest output | Accept only the declared result type and write set. Keep identity, type, versions, briefs, children, dependencies, approvals and Git state behind the [host’s entity operations](../product/entities/operations.md#default-operations). |
| View | Bind the endpoint to its session, entity, plugin and surface. Resolve local operation names within that binding only. |
| Agent | Derive the actor, scope and mode from the owning run. Route all [Planner and Refresher](../product/agents/roles.md) edits to proposals within their scope. Reject writes from Explorer and Verify. [Agent autonomy](../product/entities/agent-autonomy.md) cannot extend a grant. |

### Sandbox and rendering

Configure [WASI](https://docs.rs/wasmtime-wasi/latest/wasmtime_wasi/struct.WasiCtxBuilder.html) explicitly. Allow clocks and randomness needed by the runtime. Supply no directories, inherited environment, arguments, credentials or interactive streams. Discard stdout and stderr, overriding the lab bridge’s inherited streams. Disable TCP, UDP and name resolution. Reject imports outside the selected bridge and restricted WASI interfaces. Load only Wasm component bytes through Wasmtime, never native libraries or package-supplied compiled engine caches.

Check frames before the bridge’s object registry can deliver or queue them. Reject calls to the host root during startup, from backend instances or outside permitted input. Reject foreign handles, unexpected references, invalid message shapes and unknown methods. Match responses to outstanding requests on the same connection. Never expose a model, clipboard, agent engine or another plugin through the registry.

Before synchronous text shaping, check font handles, text sizes and UTF-8 run boundaries. Before replay, validate finite geometry, image lengths and ownership of drawing resources. Clip drawing to the assigned surface. Keep host shortcuts, permission prompts and review controls outside guest input and drawing. Treat guest strings as plain text and strip terminal control sequences.

### External tools

Only a built-in adapter may start a process. Resolve the adapter ID against the host registry at package validation. The adapter fixes the executable, argument schema, working directory and environment. Never interpret guest text as a command, path or environment override.

Tests and builds can execute repository code and reveal source in their output. Require read access to every file supplied to the tool. A `tree` selector grants metadata access only. Prepare an immutable copy of the authorized inputs, including the caller’s pending edits. Obtain one-use host approval for the adapter, arguments, input digest, caller and report recipients. Recheck authorization and the digest before launch.

Give the runner that copy, disposable writable storage and a restricted toolchain. Deny network, host secrets and worktree access. Refuse execution when isolation is unavailable. Discard generated files with the runner.

Return bounded plain-text output to the initiating caller. A view must be authorized for the corresponding `report` selector to invoke the tool. Cache reports by session, entity, binding generation, operation, arguments, input digest and audience. Separate live results from each run and iteration. Check readership again on delivery. Invalidate reports when their inputs change. Exclude reports from the tool input digest so publishing a result cannot invalidate itself.

## Instance lifetime

Use a shared Wasmtime engine. Cache compiled components by the hash of the actual Wasm bytes and the engine and bridge configuration. Two entries in one package may compile to different components. For JavaScript, cache the QuickJS component and load the authorized script into a fresh instance. Disable script watching and the collection and replay of call history.

`PluginStore` tracks three independent identities. A binding generation changes on reload or revocation. An entity generation changes on deletion or variant switch, even if a later switch restores the original tag. Each mount has its own handle. Allocate a fresh store and reference registry for every backend call and mount.

1. Adapt `PluginHost` to instantiate the verified component from memory. Obtain `root::<Guest>` and call `describe` before sending workspace data. Reject mismatches in the component interface, API identifier or operation set.
2. For a backend call, install no host root. Drop the instance when `run` finishes. For a view, install a scoped `Host` with `share_root`, subscribe to model changes and call `mount` with the snapshot and a shared GPUI `Surface`.
3. Require both a successful `mount` reply and one `SurfaceApi.attach` with a valid `ViewApi` on that surface, in either order, within the method deadline. Reject a second attachment. Send size and scale through `ViewApi`.
4. If the snapshot advanced during setup, send `changed`. Keep one update in flight and coalesce later changes into the latest full snapshot. Include changes from other views, direct edits, undo and [external changes](integrations.md#workspace-data).

On unmount, revoke the endpoint, clear the scene, release subscriptions and drop the instance. Already admitted operations remain in the [original branch session](../product/version-control/branch-context.md#agents-and-reviews). Disconnecting the view only drops its receipt listener.

When bindings or entities become invalid, permissions shrink or a session closes, invalidate affected handles first. Unmount affected views, cancel outstanding requests and discard late messages. After reload, mount authorized views from current host state. Preserve documents, undo history and pending reviews.

### View input

Associate each presented scene with its mount and snapshot revision. Serialize `mount` and `changed` calls with frame delivery. For a visible surface with nonzero size, wait for a successful reply and a fresh scene before enabling input. Fail the view if the scene misses the method deadline. Route pointer events within the surface and key events while focused.

Send each primary pointer press or nonrepeating key press in a separate `tick`. Carry its mount, focus generation and displayed revision alongside the worker request and response, outside guest control. Recheck all three before accepting at most one `Host.invoke` from the returned turn. Discard unused permission at the end of the turn.

Guest timers and input handlers can run in the same turn. The host cannot tell which callback requested an operation. Treat the press as a rate limit. Require the existing grant for every effect and collect any required confirmation in trusted host controls.

## Operation dispatch

`BranchSession.list_operations(actor, entity)` returns the current revision and authorized descriptors (qualified name, kind, argument and result schemas). Discovery reads the registry without starting a guest. `BranchSession.invoke(actor, entity, name, args, revision)` checks the host-issued actor, scope and mode before routing to a built-in handler or plugin binding.

The host issues an opaque revision for a particular session, actor, target and proposal context. Bind it to the entity and binding generations, schema, live model and buffer revisions, disk inputs and visible reports. Include the run’s overlay revision when present. A content version alone misses brief and child changes. Preserve the revision across redraws with unchanged inputs.

For each plugin request, retain a cancellable task in `PluginStore`. Associate a unique request ID with its origin and expected revision. A revision mismatch at any step returns `stale`. The caller must read the new state before resubmitting.

1. **Admit.** Resolve the target by stable ID. Check the binding, arguments, permissions and caller’s revision. For view requests, match it to the host’s input record. Queue accepted requests in order of arrival across all bindings of that entity.
2. **Capture.** At the head of the queue, recheck access and revision. Build the snapshot from `EntityStore` and `BufferStore`. Overlay only the calling run’s pending edits.
3. **Run.** Send a query or edit to the guest. Route a tool directly to its adapter. Release GPUI model borrows before awaiting a result.
4. **Validate.** Resolve the original weak session handle. Ignore late or duplicate replies. Check the reply schema. Merge proposed fields into a temporary copy. Reject the entire patch on an invalid replacement or a new [domain violation](../product/entities/validity.md).
5. **Publish.** Serialize publication with other edits to the target. Recheck authorization, cancellation, revision and any additional inputs used during validation or tool execution. Commit the result in that same model update. Resolve exactly one `Receipt` and release the queue on every exit path.

| Accepted result | Publication |
| --- | --- |
| Query | Return `Result` without changing the model. |
| Tool | Return `Tool` and publish its report to eligible views. |
| Empty or identical edit | Return `Unchanged` without a history entry or notification. |
| Direct edit | Apply all replacements as one undoable model update. Return `Applied` once buffers and versions agree. Use the same save path as manual edits. |
| Plan or refresh edit | Return `Proposed` after `ChangeStore` records the edit in the current iteration. Preserve the first base and compose subsequent edits on the proposal. |

For example, `inspector.resize` adds 10 to the width of a 130 × 90 plate. A `drawing.rotate` queued against the same revision now fails as stale. A rotation requested after the drawing receives 140 × 90 produces 90 × 140.

Store the binding identity, package digests, schema revision, approved operation and write set with each proposed edit. Before manual or automatic [plan approval](../product/changes/plan.md#approval) or [refresh application](integrations.md#applying-a-refresh), revalidate the proposal against the current schema, permissions and grants. Block obsolete or revoked contributions and retain them for inspection. Apply accepted data without rerunning guest code.

## Limits and failure handling

Keep limits outside package control. Start with these budgets.

| Resource | Limit |
| --- | --- |
| Manifest / Wasm entry | 1 MiB / 32 MiB |
| Message | 1 MiB of encoded JSON, 32 levels deep. Allow 2 MiB for the host’s `JsRuntimeApi.load` envelope, including escaping. Check this at package validation. |
| Store | 128 MiB total linear memory, 1 second per guest turn (`init` or `tick`) |
| Host-to-guest method | 5 seconds across turns, including any guest promise |
| Returned turn | 256 frames, 16 MiB total decoded data including scenes and images |
| Surface | 16 MiB retained drawing and image data |
| Queue | 32 pending operations per entity, one outstanding worker turn per store |
| Tool | 5 minutes after launch, 256 KiB combined encoded output. Drain excess and mark the report truncated. |

Wasmtime’s [memory size limit](https://docs.rs/wasmtime/latest/wasmtime/struct.StoreLimitsBuilder.html#method.memory_size) applies per memory. Use a store-wide [resource limiter](https://docs.rs/wasmtime/latest/wasmtime/trait.ResourceLimiter.html) to charge initial allocations and growth across memories. Also limit tables, instances, compiled code and concurrent workers across sessions.

Replace the lab’s unbounded channels with bounded queues. Coalesce redraws and timer wakes. Keep input presses separate. Check list lengths and charge a running allocation budget while decoding component results and synchronous imports. Stop before any allocation that would exceed the budget. Return `limit` and discard the entire turn before dispatch.

Use [epoch interruption](https://docs.wasmtime.dev/examples-interrupting-wasm.html) for runaway Wasm and a host deadline for stalled calls. An asynchronous `Host.invoke` receipt follows its operation’s lifetime. On cancellation, interrupt the worker or terminate the adapter’s process tree. Once publication commits, report its actual outcome. A failed view update cannot roll back an accepted edit.

Map failures to [API errors](plugin-api.md#failures). Discard a trapped instance and its references. Fall back to the host editor for a failed view. Require explicit retry after a load failure. Log request ID, binding, digest, operation, duration and outcome. Exclude snapshots, arguments, source, guest messages and tool output.

## Implementation checks

1. [Run the lab tests](../design/README.md#test-rust-and-javascript-plugins) as a baseline. Type-check the inspector against generated declarations. Round-trip a product inside a sum. Reject missing, unknown or multiple tags, inactive fields and malformed references.
2. Test [package installation](../specification/entity-types/package-installation.md) with two components in one package, a shared dependency change and an interrupted migration. Assert that discovery runs no guests and recovery restores a consistent registry and worktree.
3. Exercise [entity operations](../specification/entities/entity-operations.md) without views. Change a field before dequeue and during execution. Revoke a grant before approval. Check that failed requests preserve the original data and release the queue.
4. Verify denial of filesystem, network, cross-binding and unapproved tool calls. Use a fake runner to check cancellation, truncation and report isolation between two runs on the same entity.
5. Test a missing attachment, invocation before mount, concurrent timer and press, focus loss and branch switching. Switch plate → rod → plate during an edit and deliver an old scene. Check that another plate stays active.
6. Exercise the encoded script boundary, multiple linear memories, an oversized scene, a stalled promise and an infinite loop independently.
