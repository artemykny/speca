# Propagating a change

## Sources

- [Changes](../../product/changes/README.md)
- [Change propagation](../../product/changes/propagation.md)

## Scenarios

### Refresh in dependency order

**Given**

- A direct edit or an approved plan changed `tax`. Both `checkout` and `invoice` are ready to refresh against it.
- `receipt` needs an update and depends on the outdated `checkout`.

**When** the user starts propagation

**Then**

- The first iteration includes refreshes for `checkout` and `invoice`.
- `receipt` waits for `checkout`.

**When** the iteration completes with `receipt` ready

**Then**

- The next iteration starts automatically with a refresh of `receipt`.

**When** the last iteration leaves every affected entity fresh and all requested comment edits complete

**Then**

- Propagation finishes.

### Recover from an independent failure

**Given**

- A previous iteration has applied changes to `tax.md`. The current iteration has pending edits to `invoice`.

**When** the refresh of `checkout` fails and blocks propagation

**Then**

- The edits to `invoice` remain pending.
- The worktree retains the changes to `tax.md`.
- The agent’s explanation identifies the problem blocking propagation.
- The user can resume propagation after resolving the problem.
