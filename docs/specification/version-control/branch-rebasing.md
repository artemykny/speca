# Rebasing a branch

## Sources

- [Git operations](../../product/version-control/git-operations.md)

## Scenarios

### Move a change onto an updated base

**Given**

- `checkout` branches from `main` and has one commit adding `tax.md`.
- `main` has since gained a commit adding `cart.md`.

**When** the user rebases `checkout` onto `main` in Speca

**Then**

- The history of `checkout` now includes the `cart.md` commit followed by the change that adds `tax.md`.
