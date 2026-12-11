# Editing workspace content directly

## Sources

- [Workspace navigation](../../product/workspace/navigation.md)
- [Changes](../../product/changes/README.md)

## Scenarios

### Assign a different owner

**Given**

- The user has opened the `checkout` feature. Its `owner` field contains `Payments`.

**When** the user changes `owner` to `Orders` directly

**Then**

- `checkout.owner` now contains `Orders` without a planning iteration.
