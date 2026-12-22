# Checking which entities are ready for propagation

## Sources

- [Propagation eligibility](../../product/changes/propagation.md#eligibility)
- [Entity refresh](../../product/changes/refresh.md)
- [Entity freshness](../../product/entities/freshness.md)
- [Graph constraints](../../product/entities/validity.md#graph-constraints)
- [External entities](../../product/entities/external-entities.md#workspace-changes)
- [Default dependencies](../../product/entities/dependencies.md#default-dependencies)
- [Field changes](../../product/entity-types/fields.md#field-changes)

## Scenarios

### Find affected entities

**Given**

- All dependencies are valid and fresh.
- The parent of `checkout` changed, `cart` has a new brief, `receipt` has a changed dependency, and `tax` has a new comment. All four entities are valid.
- `invoice` is fresh. `refund` has a comment but is invalid.

**When** the user inspects readiness before starting propagation

**Then**

- The user sees only `checkout`, `cart`, `receipt`, and `tax` ready for refresh.

### Check an external dependency

**Given**

- Workspace entity `A` is outdated and depends on external entity `X`. All other readiness checks pass.

**When** Speca checks whether `A` is ready for propagation

**Then**

| Reference to `X` | Expected result for `A` |
| --- | --- |
| Resolves | Ready without a freshness check on `X`. |
| Unresolved | Invalid and blocked from refresh. |

### Repair an entity after its type changes

**Given**

- `checkout` was a valid, fresh `Feature`. Its last completed refresh used the definition at `v2`.
- Adding a required string content field `owner` advanced the definition to `v3`.
- All dependencies of `checkout`, including the new definition, are valid and fresh.

**When** the user checks readiness with `checkout.owner` still unset

**Then**

- `checkout` is outdated because the definition changed.
- Its invalid structure keeps it out of the ready list.

**When** the user sets `checkout.owner` to `Payments`

**Then**

- `checkout` is now ready for refresh against `Feature` at `v3`.

### Check the whole dependency chain

**Given**

- `receipt` has a comment to address and depends on `checkout`, which depends on `tax`. All other dependencies are valid and fresh.

**When** Speca checks `receipt` at the start of an iteration

**Then**

| `checkout` | `tax` | Expected result for `receipt` |
| --- | --- | --- |
| Valid and fresh | Valid and fresh | Ready |
| Outdated | Valid and fresh | Waiting for `checkout` to become fresh. |
| Invalid | Valid and fresh | Waiting for `checkout` to become valid. |
| Valid and fresh | Invalid | Waiting for `tax` to become valid. |
| Valid and fresh | Outdated | Waiting for `tax` to become fresh. |
