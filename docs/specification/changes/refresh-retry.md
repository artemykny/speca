# Retrying a refresh

## Sources

- [Refresh retries](../../product/changes/refresh.md#retries)
- [Agent autonomy](../../product/entities/agent-autonomy.md)

## Scenarios

### Start another iteration

**Given**

- `checkout` uses **Ask first**. Its refresh requires a test run.

**When** the refresh fails because the tests cannot run

**Then**

- The user can inspect the test error.

**When** the user retries

**Then**

- A new refresh iteration for `checkout` is in progress.

### Approval blocked

**When** Speca blocks approval of a refresh for `tax-spec`

**Then**

| Autonomy of `tax-spec` | Expected result |
| --- | --- |
| **Ask first** | The user can start another refresh after reviewing the error. |
| **Act independently** | A new refresh iteration starts automatically. |
