use crate::project::catalog;
use app::models::{
    fields::{first_problem, values},
    inspector::{Group, Inspector},
};

#[test]
fn branch_edits_leave_the_catalog_and_other_workspaces_unchanged() {
    let catalog = catalog();
    let mut branch = Inspector::new(catalog.clone());
    let other_branch = Inspector::new(catalog);
    let empty_workspace = Inspector::default();
    let action = |model: &Inspector| {
        values("Payment form", model)
            .into_iter()
            .find(|(field, _)| field.name == "Primary action")
            .and_then(|(_, value)| value)
    };
    branch.change(
        "Payment form",
        Group::Content,
        "Primary action",
        "Confirm".into(),
    );
    assert_eq!(action(&branch), Some("Confirm".into()));
    assert_eq!(action(&other_branch), Some("Pay now".into()));
    assert_eq!(action(&empty_workspace), None);
}

#[test]
fn each_workspace_entry_has_a_schema_and_a_unique_key() {
    let model = Inspector::new(catalog());
    let catalog = model.catalog();
    let mut names = std::collections::HashSet::new();
    for &path in catalog.entries.iter() {
        let name = catalog.key(path);
        assert!(names.insert(name), "Duplicate entity key {name}");
        assert_eq!(catalog.path(name), Some(path));
        if let Some(parent) = catalog.parent(path) {
            assert!(
                catalog.entries.contains(&parent),
                "Missing parent for {path}"
            );
            let fields = catalog.schema(catalog.kind(catalog.key(parent))).children;
            let mut matching = fields
                .iter()
                .filter(|field| catalog.members(parent, field.name).any(|p| p == path));
            let field = matching.next().expect("Every child belongs to a field");
            assert!(matching.next().is_none(), "{path} appears in two fields");
            assert!(field.kind.is_none_or(|kind| catalog.kind(name) == kind));
        }
        let fields = values(name, &model);
        if catalog.kind(name) == "Entity type" {
            assert!(!catalog.schema(name).fields.is_empty());
        } else {
            assert!(!fields.is_empty());
            assert_eq!(
                first_problem(&fields, catalog).is_some(),
                name == "Cart drawer",
                "{name}"
            );
        }
    }
}
