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

- The first iteration refreshes `checkout` and `invoice`. It excludes `receipt`.

**When** the iteration completes with `receipt` ready

**Then**

- Speca starts the next iteration for `receipt` without another user request.

**When** the last iteration leaves every affected entity fresh and all requested comment edits complete

**Then**

- Propagation finishes.

### Recover from an independent failure

**Given**

- A previous iteration has applied changes to `tax.md`. The current iteration has pending edits to `invoice`.

**When** the refresh of `checkout` fails and blocks propagation

**Then**

- The edits to `invoice` remain pending. The worktree retains the changes to `tax.md`.
- The agent explains the blocking problem so the user can resolve it and resume.
