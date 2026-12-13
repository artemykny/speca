# Propagating a change

## Sources

- [Change propagation](../../product/changes/propagation.md)
- [Refresh retries](../../product/changes/refresh.md#retries)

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

- Iteration 1 applied changes to `tax.md`. Iteration 2 has pending edits to `invoice` and a running refresh of `checkout`.

**When** the refresh of `checkout` fails and blocks propagation

**Then**

- The edits to `invoice` remain pending.
- The worktree retains the changes to `tax.md`.
- The agent’s explanation identifies the problem blocking propagation.
- Iteration 2 stays open.

**When** the user retries the refresh after resolving the problem

**Then**

- Propagation resumes in iteration 2.
- A new refresh iteration starts for `checkout`.
- The pending edits to `invoice` are unchanged.
