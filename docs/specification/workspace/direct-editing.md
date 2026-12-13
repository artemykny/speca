# Editing workspace content directly

## Sources

- [Workspace contents](../../product/workspace/configuration.md#workspace-contents)
- [Branch activation](../../product/version-control/branches.md#activation)

## Scenarios

### Assign a different owner

**Given**

- The user has opened the `checkout` feature on the selected branch. Its `owner` field contains `Payments`.

**When** the user tries to change `owner` to `Orders` directly

**Then**

- No planning iteration starts.

| Selected branch | Expected result |
| --- | --- |
| Default branch | The field is read-only and still contains `Payments`. |
| Inactive non-default branch | The field stays at `Payments` and the branch stays inactive. |
| Active branch | `checkout.owner` contains `Orders`. |
