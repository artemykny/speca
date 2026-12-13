# Inspecting a branch’s Git history

## Sources

- [Git operations](../../product/version-control/git-operations.md)
- [Branch activation](../../product/version-control/branches.md#activation)

## Scenarios

### Inspect branches that diverged

**Given**

- `billing` and `checkout` share an initial commit that adds `cart.md`.
- Since then, `billing` has one commit adding `invoice.md` and `checkout` has one adding `tax.md`.
- `billing` is active. `checkout` is inactive.

**When** the user inspects the Git history of a branch

**Then**

| Branch | Commits in its history |
| --- | --- |
| `billing` | Only the commits adding `cart.md` and `invoice.md`. |
| `checkout` | Only the commits adding `cart.md` and `tax.md`. |
