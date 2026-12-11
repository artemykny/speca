# Closing a branch

## Sources

- [Branches](../../product/version-control/branches.md)
- [Branch context](../../product/version-control/branch-context.md)

## Scenarios

### Close the current branch

**Given**

- `main` is the default. The user is on `checkout` with `Tax rules` open and a pending review.

**When** the user closes `checkout`

**Then**

- Speca switches to `main` before removing the `checkout` worktree.
- `checkout` remains an inactive Git branch with its saved tab and no pending review.

### Blocked closure

**Given**

- `main` is the default branch. Propagation is running on `checkout` and an entity refresh is running on `login`.

**When** the user tries to close a branch

**Then**

| Branch | Expected result |
| --- | --- |
| `main` | The default branch stays open. |
| `checkout` | Closing must wait until propagation stops. |
| `login` | Closing must wait until the refresh stops. |

### Uncommitted edit

**Given**

- The `checkout` worktree contains an uncommitted change to `tax.md`.

**When** the user requests closure of `checkout` without confirming a discard

**Then**

- Speca preserves the uncommitted edit to `tax.md`.
