use super::{Entry, Name, syntax};
use serde_json::{Value, json};
use std::sync::LazyLock;

// These local excerpts keep the test project independent of the installed Go version.
pub(super) static LIBRARY: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let mut entries = Vec::new();
    for (name, source) in [
        ("context", include_str!("../stdlib/context.go")),
        ("errors", include_str!("../stdlib/errors.go")),
        ("time", include_str!("../stdlib/time.go")),
    ] {
        let package = format!("Go/{name}");
        let file = format!("{package}/{name}.go");
        let tree = syntax::parse(source);
        let mut add = |path: String, kind: Name, content: Value| {
            entries.push(Entry {
                path,
                kind,
                external_source: Some("Go 1.22 source code"),
                values: json!({"Content":content}),
            });
        };
        add(package, "Go package", json!({"Name":name}));
        add(
            file.clone(),
            "Go source file",
            json!({
                "Source":source, "Imports":syntax::import_values(source, &tree)
            }),
        );
        for decl in syntax::declarations_in(source, false, &tree).expect(name) {
            add(format!("{file}/{}", decl.path), decl.kind, decl.content);
        }
    }
    entries
});
