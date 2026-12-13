# Checking which entities are ready for propagation

## Sources

- [Propagation eligibility](../../product/changes/propagation.md#eligibility)
- [Entity refresh](../../product/changes/refresh.md)
- [Entity freshness](../../product/entities/freshness.md)
- [Default dependencies](../../product/entities/dependencies.md#default-dependencies)

## Scenarios

### Find affected entities

**Given**

- All dependencies are valid and fresh.
- The parent of `checkout` changed, `cart` has a new brief, `receipt` has a changed dependency, and `tax` has a new comment. All four entities are valid.
- `invoice` is fresh. `refund` has a comment but is invalid.

**When** the user inspects readiness before starting propagation

**Then**

- The user sees only `checkout`, `cart`, `receipt`, and `tax` ready for refresh.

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
