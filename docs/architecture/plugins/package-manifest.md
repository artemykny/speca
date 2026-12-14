# Package manifest

Speca reads the TOML manifest of an [entity type package](../../product/entity-types/packages.md) to discover its types, views, and operations without loading plugin code.

## Operation signatures

Speca uses these signatures to [check references to an entity type](../../specification/entity-types/type-removal.md#check-references-from-another-type).

```rust
/// An argument or return type, such as a boolean, string, or entity type.
struct Type;

struct OperationSignature {
    /// Map argument names to types. Use `{}` in TOML for no arguments.
    arguments: Map<String, Type>,
    returns: Type,
}
```

## Type entries

`operations` includes the [required default operations](../../product/entities/operations.md#default-operations) and any type-specific operations.

```rust
struct TypeEntry {
    /// Type display name.
    name: String,
    /// Names of the views available for this type.
    views: Vec<String>,
    /// Each key names an operation on this type.
    operations: Map<String, OperationSignature>,
}
```

## Package fields

```rust
/// Identifies one entity instance.
struct EntityId;

/// Identifies an entity type, such as `go_test`.
struct TypeId;

struct PackageManifest {
    /// The package entity's ID.
    id: EntityId,
    /// Package display name.
    name: String,
    types: Map<TypeId, TypeEntry>,
}
```

## Go code example

```toml
# This excerpt omits the default operation signatures.
id = "go_code"
name = "Go code"

[types.go_package]
name = "Go package"
views = ["file_tree"]
# Run the whole suite. Set verbose to true for detailed output.
operations.test = { arguments = { verbose = "boolean" }, returns = "string" }

[types.go_source_file]
name = "Go source file"
views = ["code_editor"]
operations.format = { arguments = {}, returns = "string" }

[types.go_test]
name = "Go test"
views = ["code_editor"]
# Run only the selected test.
operations.test = { arguments = {}, returns = "string" }
```
