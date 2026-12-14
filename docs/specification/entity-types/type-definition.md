# Defining an entity type

## Sources

- [Entity type definition](../../product/entity-types/definition.md)
- [Field types in the UI](../../product/entity-types/fields.md#field-types-in-the-ui)
- [Entity type packages](../../product/entity-types/packages.md)
- [Entities without content fields](../../product/entities/structure.md#content)
- [Code integration operations](../../product/entities/operations.md#integrations)

## Scenarios

### Derive operations from fields

**Given**

- The user is defining `Feature` in the workspace using the UI.

**When** the user tries to define the fields and children

**Then**

| Definition | Expected result for a `Feature` |
| --- | --- |
| Markdown brief field `intent` | The user can enter formatted instructions. |
| String `owner` and selection `status` with `draft` and `approved` | The user can assign an owner and choose a defined status. |
| Number `priority` and boolean `public` | The entity accepts `2` and `false` respectively. |
| A `market` field of type `Region` | The user can supply a `Region` entity. |
| Array of `Region` entities and a string-keyed map of numbers | The user can supply a list of regions and a count for each named region. |
| Map with numeric keys | The user cannot define this field in the UI. |
| A named child `overview` of type `Spec` | The user can add a `Spec` as `overview`. |
| A `specs` collection of `Spec` children | The user can add a `Spec` child to the collection. |

### Define custom behavior with a plugin

**Given**

- The user defined `Feature` in a local `Product` package through the UI.
- A package with a Rust plugin defines a `Code directory` with these properties.
  - **Brief fields** — `intent`, a text field describing what the code should implement.
  - **Content fields** — none.
  - **Children** — a collection of directory and file entities.
  - **Operations** — a test operation provided by a code integration.
  - **UI presentation** — a file tree and test and build output.

**When** the user adds the package containing the plugin to the workspace

**Then**

- The workspace package list includes both packages.
- A `Code directory` entity accepts a brief without requiring content fields.
- The entity shows its files and directories in a tree.
- The entity displays test and build output.
- Its supported operations include the test operation.

**When** the user defines a named child `client` on `Feature` in the UI

**Then**

- The user can choose the plugin’s `Code directory` type for `client`.

### Try to define a plugin in JavaScript

**Given**

- `Code directory` has no `format` operation.

**When** the author tries to define `format` through the SDK using only JavaScript

**Then**

- The list of supported operations on `Code directory` still omits `format`.
