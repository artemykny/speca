# Editing workspace content directly

## Sources

- [Workspace contents](../../product/workspace/configuration.md#workspace-contents)

## Scenarios

### Assign a different owner

**Given**

- The user has opened the `checkout` feature. Its `owner` field contains `Payments`.

**When** the user changes `owner` to `Orders` directly

**Then**

- `checkout.owner` contains `Orders`.
- No planning iteration starts.
