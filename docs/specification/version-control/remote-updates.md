# Retrieving remote commits

## Sources

- [Git operations](../../product/version-control/git-operations.md)
- [Shared and local data](../../product/workspace/configuration.md#shared-and-local-data)
- [Entity freshness](../../product/entities/freshness.md)
- [Worktrees](../../product/version-control/worktrees.md)

## Scenarios

### Inspect an incoming commit before pulling

**Given**

- `main` tracks `origin/main`. The remote has one new commit and the local worktree is clean.

**When** the user fetches from `origin` in Speca

**Then**

- The new commit appears in the history of `origin/main`.
- Local `main` stays at its previous commit.

**When** the user pulls into `main`

**Then**

- Local `main` includes the incoming commit.

### Pull a changed dependency into one worktree

**Given**

- The active branches `billing` and `checkout` have clean worktrees. On both, `invoice` is fresh and uses `tax.rate` at `v2`.
- `billing` tracks `origin/billing` and is one commit behind. That commit advances `tax.rate` to `v3` without refreshing `invoice`.

**When** the user fetches from `origin`

**Then**

- Both worktrees still show `tax.rate` at `v2` and `invoice` as fresh.

**When** the user pulls the commit into `billing`

**Then**

| Branch | Current `tax.rate` | Version recorded by `invoice` | Status of `invoice` |
| --- | --- | --- | --- |
| `billing` | `v3` | `v2` | Outdated |
| `checkout` | `v2` | `v2` | Fresh |
