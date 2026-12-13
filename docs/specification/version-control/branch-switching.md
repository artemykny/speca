# Switching between active branches

## Sources

- [Branch context](../../product/version-control/branch-context.md)
- [Worktrees](../../product/version-control/worktrees.md)

## Scenarios

### Switch away from ongoing work and return

**Given**

- Both `billing` and `checkout` are active. The user is on `billing`.
- The user has replaced the only open tab, `Overview`, with `Product brief`.
- The only saved tab on `checkout` is `Checkout design`.
- The user has an uncommitted edit to `tax.md` on `billing`. The copy on `checkout` is clean.
- An agent is running in the `billing` worktree.
- A review of changes to `login` is pending on `billing`.

**When** the user switches to `checkout`

**Then**

- Only `Checkout design` is open.
- `tax.md` is unchanged in the `checkout` worktree.
- The same agent continues working in the `billing` worktree.

**When** the user switches back to `billing`

**Then**

- Only `Product brief` is open.
- The uncommitted edit to `tax.md` is intact on `billing`.
- The user can still review the pending changes to `login`.
