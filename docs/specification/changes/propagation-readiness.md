# Checking which entities are ready for propagation

## Sources

- [Change propagation](../../product/changes/propagation.md)

## Scenarios

### Find affected entities

**Given**

- Four valid entities have valid, fresh dependencies.
- The parent of `checkout` changed, `cart` has a new brief, `receipt` has a changed dependency, and `tax` has a new comment.

**When** the user inspects readiness before starting propagation

**Then**

- The user sees `checkout`, `cart`, `receipt`, and `tax` ready for refresh.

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
