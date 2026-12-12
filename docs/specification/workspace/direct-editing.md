# Editing workspace content directly

## Sources

- [Workspace navigation](../../product/workspace/navigation.md)
- [Change propagation](../../product/changes/propagation.md)

## Scenarios

### Assign a different owner

**Given**

- The user has opened the `checkout` feature. Its `owner` field contains `Payments`.

**When** the user changes `owner` to `Orders` directly

**Then**

- `checkout.owner` contains `Orders`.
- No planning iteration starts.
