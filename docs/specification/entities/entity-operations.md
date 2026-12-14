# Using type-specific operations

## Sources

- [Default operations](../../product/entities/operations.md#default-operations)
- [Integrations](../../product/entities/operations.md#integrations)
- [Entity type definition](../../product/entity-types/definition.md)

## Scenarios

### Choose which tests to run

**Given**

- The `auth` Go package contains two tests, `TestEmptyEmail` and `TestExpiredCode`.
- The integration exposes `test` on both the package and each test. It reports each test it runs by name.

**When** the agent lists the supported operations on `auth` and `TestExpiredCode`

**Then**

- Both lists include `test` alongside the default operations.

**When** the agent runs `test` on the selected entity

**Then**

| Target | Tests in the output |
| --- | --- |
| Package `auth` | Both `TestEmptyEmail` and `TestExpiredCode` |
| Individual test `TestExpiredCode` | Only `TestExpiredCode` |

### Edit a child’s content

**Given**

- The `login.js` file exposes a content edit operation.

**When** the agent uses the file’s operation to change the validation message to `Email required`

**Then**

- Reading the file’s content through the entity API returns `Email required` in the validation message.
