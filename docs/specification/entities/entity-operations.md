# Using type-specific operations

## Sources

- [Default operations](../../product/entities/operations.md#default-operations)
- [Integrations](../../product/entities/operations.md#integrations)
- [Entity type definition](../../product/entity-types/definition.md)

## Scenarios

### Run a check on a child’s code

**Given**

- A `Code directory` named `client` contains `login.js`. Its integration exposes a test operation.
- The test suite for `client` reports each test by name and includes `rejects empty email`.

**When** the agent lists the supported operations on `client`

**Then**

- The list includes the test operation alongside the default entity operations.

**When** the agent runs that operation

**Then**

- The integration’s test output for `client` includes a result for `rejects empty email`.

### Edit a child’s content

**Given**

- The `login.js` file exposes a content edit operation.

**When** the agent uses the file’s operation to change the validation message to `Email required`

**Then**

- Reading the file’s content through the entity API returns `Email required` in the validation message.
