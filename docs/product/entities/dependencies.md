# Entity dependencies

Every entity except the definition of `Entity type` depends on its [type definition](../entity-types/definition.md). Each child depends on its parent. A dependency can reference only a whole entity or one of its content fields. Each reference records the version ID used.

For example, a spec can depend on another feature's `limitations` content field.

## Graph constraints

Speca checks each dependency against these constraints.

- Every reference must resolve to an existing entity or field.
- An entity's dependencies cannot include both a whole entity and a content field of that same entity.
- No entity may depend on itself, directly or indirectly.
- A parent cannot depend on its children or their content fields.

## Deleting an entity or content field

Only an entity’s parent can delete it. By default, deleting an entity removes references to it and its content fields. Deleting a single content field removes references to that field.

Approving a plan confirms its proposed deletions. Outside a plan, Speca asks the user to confirm and lets them keep affected references unresolved. Speca skips this prompt when an agent deletes an entity whose parent is set to **Act independently**.

## Freshness

An entity is outdated if any of the following apply.

- Its brief is out of date.
- The entity’s current dependencies differ from those used in its last completed refresh, either in which entities or fields it references or in their versions.
- The entity has at least one [unaddressed comment](../changes/entity-refresh.md#comments).

Otherwise, the entity is fresh.
