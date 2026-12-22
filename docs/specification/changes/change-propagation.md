# Propagating a change

## Sources

- [Change propagation](../../product/changes/propagation.md)
- [Refresh context](../../product/changes/refresh.md#context)
- [Refresh result](../../product/changes/refresh.md#result)
- [Refresh retries](../../product/changes/refresh.md#retries)
- [Entity freshness](../../product/entities/freshness.md)
- [Entity and field versions](../../product/entities/versions.md)
- [Field changes](../../product/entity-types/fields.md#field-changes)
- [Branch activation](../../product/version-control/branches.md#activation)
- [External entities](../../product/entities/external-entities.md#workspace-changes)

## Scenarios

### Start propagation on the selected branch

**Given**

- A committed change to `tax` left `invoice` ready for refresh on each branch.
- `main` is the default branch, `checkout` is inactive, and `billing` is active.

**When** the user tries to propagate the change

**Then**

| Selected branch | Expected result |
| --- | --- |
| `main` | No propagation starts. |
| `checkout` | No propagation starts. `checkout` stays inactive. |
| `billing` | The first iteration refreshes `invoice` on `billing` only. |

### Propagate an external version change

**Given**

- On an active branch, workspace entity `A` depends on external entity `X`. Workspace entity `B` depends on `A`.
- `X` advanced to `v2`. All workspace entities are valid and only `A` is outdated.

**When** the user propagates the version change

**Then**

- The first iteration refreshes `A` using `X` at `v2`.
- No iteration refreshes `X`.

**When** the first iteration completes with `A` fresh

**Then**

| Result of refreshing `A` | Expected result for `B` |
| --- | --- |
| Only the recorded version of `X` changes | `B` stays fresh. Propagation finishes. |
| The content of `A` changes | `B` becomes outdated. The next iteration refreshes it. |

### Refresh in dependency order

**Given**

- A direct edit or an approved plan changed `tax`. Both `checkout` and `invoice` are ready to refresh against it and use **Ask first**.
- `receipt` needs an update. Its only blocker is the outdated `checkout`.

**When** the user starts propagation

**Then**

- The first iteration includes refreshes for `checkout` and `invoice`.
- `receipt` waits for `checkout`.

**When** the user approves the edits to `checkout` while the proposal for `invoice` awaits review

**Then**

- `receipt` is ready but its refresh has not started.
- The first iteration still awaits approval of `invoice`.

**When** the user approves the edits to `invoice`

**Then**

- The first iteration completes.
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

### Wait for both dependencies when one needs another refresh

**Given**

- Iteration 1 refreshes `checkout` and `invoice`. The only other affected entity, `receipt`, is valid.
- `receipt` depends on `checkout.total` and `invoice.number`. A comment asks for an example using both values.
- The Refresher reads `tax.rate` at `v3` for `checkout`. The user saves a new rate at `v4` before the refresh finishes. Only `checkout` depends on the rate.
- All other dependencies are valid and fresh.

**When** iteration 1 completes with `invoice.number` set to `A17` and `checkout.total` calculated using `v3`

**Then**

- `invoice` is fresh.
- `checkout` is still outdated.
- Speca automatically starts iteration 2 for `checkout` alone, using `tax.rate` at `v4`.
- `receipt` still waits for `checkout`.

**When** iteration 2 completes with `checkout` fresh and its total corrected to `106`

**Then**

- Iteration 3 starts one refresh of `receipt`.
- The Refresher receives the comment, the total `106`, and the invoice number `A17`.

### Explain why no entity can run

**Given**

- The current iteration is refreshing `invoice`. A comment asking for a tax example on `checkout` is the only work waiting for a later iteration.
- The sole blocker is a dependency on `tax`, which is invalid because the required field `tax.region` is unset.

**When** the current iteration finishes with `invoice` fresh

**Then**

- No refresh starts for `checkout`.
- Propagation remains incomplete.
- The agent explains that the user must set `tax.region` before propagation can refresh `checkout`.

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
