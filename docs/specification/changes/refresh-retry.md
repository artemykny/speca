# Retrying a refresh

## Sources

- [Retrying a refresh](../../product/changes/entity-refresh.md#retrying-a-refresh)

## Scenarios

### Start another iteration

**Given**

- `checkout` uses **Ask first**. Its refresh failed because tests could not run.

**When** the user retries after inspecting the error

**Then**

- A new refresh iteration for `checkout` is in progress.

### Approval blocked

**When** Speca blocks approval of a refresh for `tax-spec`

**Then**

| Autonomy of `tax-spec` | Expected result |
| --- | --- |
| **Ask first** | The user can start another refresh after reviewing the error. |
| **Act independently** | A new refresh iteration starts automatically. |
