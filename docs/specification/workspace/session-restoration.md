# Resuming work after restarting Speca

## Sources

- [Branch activation](../../product/version-control/branches.md#activation)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Return to two active branches

**Given**

- `billing` and `checkout` are active. `checkout` has a saved `Tax rules` tab.
- An Explorer session is running on `billing` and a Refresher session on `checkout`.

**When** the user closes Speca

**Then**

- Both agents stop.

**When** the user reopens Speca

**Then**

- Both branches are still active.
- The user can resume each of the two existing agent sessions.

**When** the user returns to `checkout`

**Then**

- The saved `Tax rules` tab is open.
