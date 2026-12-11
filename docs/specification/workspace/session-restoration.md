# Resuming work after restarting Speca

## Sources

- [Branches](../../product/version-control/branches.md)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Return to two active branches

**Given**

- `main` and `checkout` are active. `checkout` has a saved `Tax rules` tab.
- An Explorer session is running on `main` and a Planner session on `checkout`.

**When** the user closes Speca

**Then**

- Both agents stop.

**When** the user reopens Speca

**Then**

- Both branches are still active.
- The user can resume each of the two existing agent sessions.

**When** the user returns to `checkout`

**Then**

- The saved `Tax rules` tab is available.
