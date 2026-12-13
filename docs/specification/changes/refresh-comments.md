# Guiding a refresh with comments

## Sources

- [Refresh comments](../../product/changes/refresh.md#comments)
- [Workspace contents](../../product/workspace/configuration.md#workspace-contents)
- [Entities without content fields](../../product/entities/structure.md#content)
- [Refresh context](../../product/changes/refresh.md#context)

## Scenarios

### Comment on a collection without content fields

**Given**

- On an active branch, `features` is a valid collection with no content fields. It contains `login`.

**When** the user leaves the comment `Add a checkout feature` on `features`

**Then**

- The comment is visible on the collection.

**When** the Refresher starts the next refresh of `features`

**Then**

- The agent receives the request to add `checkout` alongside the existing child `login`.

### Carry unfinished work into a retry

**Given**

- The user leaves two comments on `checkout`, one requesting a tax example and one requesting a rounding check.

**When** the Refresher adds the tax example

**Then**

- Both comments remain visible during the refresh.

**When** the refresh fails before checking rounding

**Then**

- The example comment is hidden.
- The rounding comment remains visible.

**When** the user retries the refresh

**Then**

- The Refresher receives the outstanding rounding request.

**When** the retry succeeds after checking rounding

**Then**

- Both comments are hidden.
