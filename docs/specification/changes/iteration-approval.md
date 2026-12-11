# Approving a propagation iteration

## Sources

- [Running an iteration](../../product/changes/propagation.md#running-an-iteration)

## Scenarios

### Choose who approves

**Given**

- All refreshes in an iteration with `checkout` and `invoice` succeeded.

**When** Speca checks whether the iteration can finish

**Then**

| Autonomy | Remaining work | Expected result |
| --- | --- | --- |
| Both **Act independently** | All edits applied and conflicts resolved | The iteration completes automatically. |
| Both **Act independently** | An unresolved file conflict | The iteration stays open. |
| Only `invoice` uses **Ask first** | Only `checkout` has edits | The user reviews the changes even though `invoice` needed none. |
| One or both use **Ask first** | No edits | The user approves the iteration itself. |

### Approve changes separately

**Given**

- `checkout` and `invoice` have pending edits. `checkout` uses **Ask first**.

**When** the user approves only the changes to `checkout`

**Then**

- The iteration remains open for `invoice`.

**When** the user requests a revision to `invoice` with feedback

**Then**

- The user can review the revised changes before approval.

**When** the user approves the remaining changes

**Then**

- The iteration completes.

### Approve together

**Given**

- The user is reviewing valid, conflict-free changes to `checkout` and `invoice`. Both use **Ask first**.

**When** the user approves all changes at once

**Then**

- The iteration completes without a separate approval for either entity.
