# Propagating a change

## Sources

- [Change propagation](../../product/changes/propagation.md)
- [Refresh retries](../../product/changes/refresh.md#retries)
- [Entity freshness](../../product/entities/freshness.md)
- [Entity and field versions](../../product/entities/versions.md)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Work in progress](../../product/version-control/branches.md#work-in-progress)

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

### Recheck a previously fresh dependent

**Given**

- The user started propagation after editing `tax`. The first iteration refreshes `checkout`.
- `receipt` is valid and fresh. Its only reference to `checkout` is `checkout.rate`, recorded at `v3`.
- All other dependencies are valid and fresh. No other work is pending.

**When** the first iteration finishes with `checkout` valid and fresh

**Then**

| Result of refreshing `checkout` | Expected result for `receipt` |
| --- | --- |
| Only the recorded version of `tax` changes | `receipt` stays fresh. Propagation finishes. |
| The only content edit changes `checkout.owner` | `receipt` stays fresh. Propagation finishes. |
| `checkout.rate` advances to `v4` | `receipt` becomes outdated. The next iteration starts automatically and refreshes it. |

### Explain why no entity can run

**Given**

- The current iteration is refreshing `invoice`. A comment asking for a tax example on `checkout` is the only work waiting for a later iteration.
- The sole blocker is a dependency on `tax`, which is invalid because the required field `tax.region` is unset.

**When** the current iteration finishes with `invoice` fresh

**Then**

- No refresh starts for `checkout`.
- Propagation remains incomplete.
- The agent explains that the user must set `tax.region` before `checkout` can refresh.

**When** the user cancels propagation

**Then**

- Propagation stops waiting for `tax.region`.

**When** the user sets `tax.region`

**Then**

- The canceled propagation does not start another iteration.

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
