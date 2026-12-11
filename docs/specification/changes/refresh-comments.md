# Guiding a refresh with comments

## Sources

- [Refresh comments](../../product/changes/entity-refresh.md#comments)

## Scenarios

### Carry unfinished work into a retry

**Given**

- The user leaves two comments on `checkout`, one requesting a tax example and one requesting a rounding check.

**When** the next refresh addresses the example but fails before checking rounding

**Then**

- The example comment is hidden.
- The rounding comment remains visible.

**When** the user retries the refresh

**Then**

- The Refresher receives the outstanding rounding request.
