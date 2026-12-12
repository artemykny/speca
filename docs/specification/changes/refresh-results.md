# Reporting a refresh result

## Sources

- [Refresh result](../../product/changes/entity-refresh.md#result)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Verified result

**Given**

- The Refresher has checked the tax example against the brief, `tax-rules`, and the user’s comment.

**When** the Refresher reports that all requirements are satisfied

**Then**

| Outcome | Expected call |
| --- | --- |
| The Refresher corrected a rate | `success(summary)` describes the correction and the validation results. |
| The rate was already correct | `success(summary)` explains why no edit was needed and reports the validation results. |

### Unresolved requirements

**Given**

- The Refresher cannot determine what tax rule to apply to `checkout`.

**When** the Refresher reports a problem that prevents completion

**Then**

| Problem | Required information in `error(details)` |
| --- | --- |
| `checkout` requires tax-inclusive prices while `tax-rules` forbids them | The contradictory requirements and both entity names. |
| The applicable region is unknown | A question asking which region to use. |

### Tests fail to start after an edit

**Given**

- The Refresher has updated the example in `tax.md`. Checking the rounding rule requires a test run.

**When** the test runner fails to start

**Then**

- `error(details)` reports the startup failure, the edit to `tax.md`, and the unfinished rounding check.
