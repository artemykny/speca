# Defining an entity type

## Sources

- [Entity type definition](../../product/entity-types/definition.md)
- [Defining an entity type](../../product/entity-types/creation.md#define-an-entity-type)

## Scenarios

### Derive operations from fields

**Given**

- The user is defining `Feature` in the workspace using the UI.

**When** the user defines the brief, content, and child collection

**Then**

| Definition | Expected result for a `Feature` |
| --- | --- |
| Markdown brief field `intent` | The user can enter formatted instructions. |
| String `owner` and selection `status` with `draft` and `approved` | The user can assign an owner and choose a defined status. |
| Number `priority` and boolean `public` | The entity accepts `2` and `false` respectively. |
| Array of `Region` entities and a string-keyed map of numbers | The user can supply a list of regions and a count for each named region. |
| A `specs` collection of `Spec` children | The user can add a `Spec` child to the collection. |

### Define custom behavior in JavaScript

**Given**

- A workspace contains a package created through the UI.

**When** the user adds a JavaScript SDK package defining a `Code directory` with a file tree and a test operation

**Then**

- The workspace package list includes both packages.
- A `Code directory` entity shows its file tree.
- Its supported operations include the test operation.
