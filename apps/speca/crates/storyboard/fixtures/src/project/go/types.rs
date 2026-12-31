use super::super::fields::{INTENT, ITEMS, collection};
use app::{
    entities::CustomType,
    models::{
        fields::{Field, Kind::*, Schema},
        inspector::Group::Content,
    },
};
use components::Icon;

// The SDK package supplies the views and operations for these schemas.
macro_rules! go_type {
    (@review "layered_package") => { Some(super::layers::review) };
    (@review $other:literal) => { None };
    (@source "structured_source") => {
        Some(app::entities::SourceView {
            snapshot: super::source::snapshot,
            highlight: super::source::highlight,
            save: super::source::save,
        })
    };
    (@source $other:literal) => { None };
    ($id:literal, $name:literal, $icon:ident, $view:tt, $operations:expr,
     $children:expr, $($field:literal => $kind:expr),+ $(,)?) => {
        CustomType {
            package: "Go code",
            id: $id,
            schema: Schema {
                name: $name,
                fields: &[INTENT, $(Field::new(Content, $field, $kind)),+],
                children: $children,
            },
            icon: Icon::$icon,
            view: $view,
            operations: $operations,
            render: super::view::render,
            source: go_type!(@source $view),
            review_package: go_type!(@review $view),
            sidebar: Some(super::sidebar::render),
            brief_changed: super::source::brief_changed,
        }
    };
}

pub(super) const SOURCE_CHILDREN: &[app::models::fields::ChildField] = &[
    collection("Structs", "Go struct"),
    collection("Interfaces", "Go interface"),
    collection("Types", "Go type"),
    collection("Aliases", "Go type alias"),
    collection("Constants", "Go constant"),
    collection("Variables", "Go variable"),
    collection("Functions", "Go function"),
    collection("Methods", "Go method"),
    collection("Tests", "Go test"),
    collection("Benchmarks", "Go benchmark"),
    collection("Examples", "Go example"),
    collection("Fuzz tests", "Go fuzz test"),
];

pub(in crate::project) const TYPES: &[CustomType] = &[
    go_type!("go_module", "Go module", Layers, "package_tree", &["build", "test"], ITEMS,
        "Module path" => Text, "Go version" => Text, "Dependencies" => Array(&Text)),
    go_type!("go_package", "Go package", Box, "layered_package", &["build", "test"],
        &[collection("Files", "Go source file")], "Name" => Text, "Documentation" => Text),
    go_type!("go_source_file", "Go source file", File, "structured_source", &["format"],
        SOURCE_CHILDREN, "Source" => Text, "Imports" => Array(&Map(&Text))),
    go_type!("go_struct", "Go struct", Box, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Type parameters" => Array(&Text), "Fields" => Array(&Map(&Text))),
    go_type!("go_interface", "Go interface", Layers, "structured_source", &["implementations"], &[],
        "Name" => Text, "Type parameters" => Array(&Text), "Embedded interfaces" => Array(&Text),
        "Methods" => Array(&Map(&Text))),
    go_type!("go_type", "Go type", Type, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Underlying type" => Text, "Type parameters" => Array(&Text)),
    go_type!("go_type_alias", "Go type alias", Type, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Target type" => Text),
    go_type!("go_constant", "Go constant", Tag, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Type" => Text, "Expression" => Text),
    go_type!("go_variable", "Go variable", Tag, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Type" => Text, "Initializer" => Text),
    go_type!("go_function", "Go function", Code, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Type parameters" => Array(&Text), "Parameters" => Array(&Text),
        "Results" => Array(&Text), "Body" => Text),
    go_type!("go_method", "Go method", Code, "structured_source", &["find_usages"], &[],
        "Name" => Text, "Receiver" => Text, "Parameters" => Array(&Text),
        "Results" => Array(&Text), "Body" => Text),
    go_type!("go_test", "Go test", CheckCircle, "structured_source", &["test"], &[],
        "Name" => Text, "Body" => Text),
    go_type!("go_benchmark", "Go benchmark", ChartBar, "structured_source", &["benchmark"], &[],
        "Name" => Text, "Body" => Text),
    go_type!("go_example", "Go example", FileText, "structured_source", &["example"], &[],
        "Name" => Text, "Body" => Text, "Expected output" => Text),
    go_type!("go_fuzz_test", "Go fuzz test", Lightning, "structured_source", &["fuzz"], &[],
        "Name" => Text, "Body" => Text),
];
