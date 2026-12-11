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

- `main` becomes the current branch before the `checkout` worktree is removed.
- Git no longer lists a worktree for `checkout`.
- Git still lists `checkout` as a branch.
- `checkout` is inactive.
- Its saved tabs still include `Tax rules`.
- The review is no longer pending.

### Blocked closure

**Given**

- `main` is the default branch. Propagation is running on `checkout` and an entity refresh is running on `login`.

**When** the user tries to close a branch

**Then**

| Branch | Expected result |
| --- | --- |
| `main` | The default branch stays open. |
| `checkout` | `checkout` stays open while propagation runs. |
| `login` | `login` stays open while the refresh runs. |

### Uncommitted edit

**Given**

- The `checkout` worktree contains an uncommitted change to `tax.md`.

**When** the user requests closure of `checkout` without confirming a discard

**Then**

- The `checkout` worktree still contains the uncommitted edit to `tax.md`.
