# Switching between active branches

## Sources

- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Switch away from ongoing work and return

**Given**

- Both `main` and `checkout` are active. The user is on `main`.
- The user has replaced the only open tab, `Overview`, with `Product brief`.
- The only saved tab on `checkout` is `Checkout design`.
- An agent is running in the `main` worktree.
- A review of changes to `login` is pending on `main`.

**When** the user switches to `checkout`

**Then**

- Only `Checkout design` is open.
- The same agent continues working in the `main` worktree.

**When** the user switches back to `main`

**Then**

- Only `Product brief` is open.
- The user can still review the pending changes to `login`.
