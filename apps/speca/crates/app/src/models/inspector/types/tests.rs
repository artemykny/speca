use super::*;
use crate::{
    entities::Catalog,
    models::inspector::{
        Document,
        Group::{Brief, Content},
        children::Destination,
    },
};
use serde_json::{Value, json};

fn definition(name: Name, fields: Vec<Field>) -> Definition {
    Definition {
        name,
        fields,
        ..Default::default()
    }
}

fn package(name: Name, types: Vec<Definition>) -> Package {
    Package {
        name,
        source: Source::Local,
        types,
    }
}

fn release(name: Name, repository: Name, types: Vec<Definition>) -> Release {
    Release {
        package: Package {
            name,
            source: Source::Git {
                repository,
                path: name,
                revision: "new",
            },
            types,
        },
        renames: vec![],
    }
}

fn workspace() -> Inspector {
    let doc = |name, kind, dependencies| Document {
        name,
        kind,
        dependencies,
        ..Default::default()
    };
    let documents = [
        doc("Entity types", "Folder", &[]),
        doc("Feature", "Entity type", &[]),
        doc("Spec", "Entity type", &[]),
        doc("login", "Feature", &["Feature"]),
        doc("checkout", "Feature", &["Feature"]),
        doc("migration-plan", "Note", &["login", "checkout"]),
    ];
    let paths = [
        "Entity types/",
        "Entity types/Feature",
        "Entity types/Spec",
        "login",
        "checkout",
        "migration-plan",
    ];
    let feature = definition(
        "Feature",
        vec![
            Field::new(Content, "owner", Kind::Text),
            Field::new(
                Content,
                "status",
                Kind::Choice(&["draft", "approved", "unused"]),
            ),
        ],
    );
    let values = [
        (
            "login",
            json!({"Content":{"owner":"Identity","status":"draft"}}),
        ),
        (
            "checkout",
            json!({"Content":{"owner":"Payments","status":"approved"}}),
        ),
    ];
    let catalog = Catalog::new(&paths, &documents, &[], values)
        .with_library(Library {
            root: "Entity types/",
            packages: vec![package(
                "Product",
                vec![feature, definition("Spec", vec![])],
            )],
            marketplace: vec![],
        })
        .with_field_references(&["migration-plan"], "login", "owner", 5);
    Inspector::new(catalog)
}

fn product(m: &Inspector) -> Package {
    m.catalog.library.package("Product").unwrap().clone()
}

#[test]
fn additions_leave_even_optional_fields_unset_and_branch_local() {
    let mut m = workspace();
    let original = m.clone();
    let mut p = product(&m);
    p.types[0]
        .fields
        .push(Field::new(Content, "notes", Kind::Text).optional());
    let update = Update::local(p);
    let review = m.review(&update);
    assert_eq!(review.affected_count(), 2);
    assert!(review.invalid);
    assert!(m.apply_types(update, false));
    assert!(
        m.entity_problem("login")
            .unwrap()
            .contains("mark this field empty")
    );
    m.change("login", Content, "notes", Value::Null);
    assert!(m.entity_problem("login").is_none());
    assert!(m.entity_problem("checkout").is_some());
    assert!(original.entity_problem("checkout").is_none());
}

#[test]
fn rename_migrates_original_saved_and_pending_values_and_field_references() {
    let mut m = workspace();
    m.change("login", Content, "owner", "Staff".into());
    m.save("login");
    m.change("login", Content, "owner", "Identity team".into());
    let mut p = product(&m);
    p.types[0].fields[0].name = "team";
    let mut update = Update::local(p);
    update.renames.push(Rename {
        ty: "Feature",
        group: Content,
        from: "owner",
        to: "team",
    });
    assert_eq!(m.review(&update).references, 1);
    assert!(m.apply_types(update, false));
    assert!(m.value("login", Content, "owner").is_none());
    assert_eq!(m.saved_value("login", Content, "team").unwrap(), "Staff");
    assert_eq!(m.value("login", Content, "team").unwrap(), "Identity team");
    assert_eq!(m.value("checkout", Content, "team").unwrap(), "Payments");
    assert_eq!(
        m.catalog.reference_field("migration-plan", "login"),
        Some("team")
    );
    assert_eq!(m.catalog.field_version("login", "team"), 5);
    assert!(m.entity_problem("migration-plan").is_none());
    m.revert("login", Content, "team");
    assert_eq!(m.value("login", Content, "team").unwrap(), "Identity");
}

#[test]
fn deleting_a_field_only_cleans_references_to_that_field() {
    for keep in [false, true] {
        let mut m = workspace();
        let mut p = product(&m);
        p.types[0].fields.remove(0);
        let update = Update::local(p);
        let review = m.review(&update);
        assert!(review.destructive);
        assert!(review.removes_references());
        assert!(m.value("login", Content, "owner").is_some());
        assert!(m.apply_types(update, keep));
        assert!(m.value("login", Content, "owner").is_none());
        assert!(m.dependencies("migration-plan").any(|d| d == "checkout"));
        assert_eq!(m.dependencies("migration-plan").any(|d| d == "login"), keep);
        assert_eq!(m.entity_problem("migration-plan").is_some(), keep);
        assert!(m.entity_problem("login").is_none());
    }
}

#[test]
fn only_used_selection_options_require_confirmation() {
    let mut m = workspace();
    for used in [false, true] {
        let mut p = product(&m);
        p.types[0].fields[1].kind = if used {
            Kind::Choice(&["approved"])
        } else {
            Kind::Choice(&["draft", "approved"])
        };
        let update = Update::local(p);
        let review = m.review(&update);
        assert_eq!(review.destructive, used);
        assert_eq!(review.affected_count(), usize::from(used));
        assert!(m.apply_types(update, false));
    }
    assert_eq!(m.value("login", Content, "status").unwrap(), "draft");
    assert!(
        m.entity_problem("login")
            .unwrap()
            .contains("no longer available")
    );
    assert!(m.entity_problem("checkout").is_none());
    m.change("login", Content, "status", "approved".into());
    assert!(m.entity_problem("login").is_none());
}

#[test]
fn a_named_child_can_be_added_once_and_renamed_without_losing_its_contents() {
    let mut m = workspace();
    let mut p = product(&m);
    p.types[0].children.push(ChildField {
        name: "overview",
        kind: Some("Spec"),
        named: true,
    });
    assert!(m.apply_types(Update::local(p.clone()), false));
    let dest = Destination {
        parent: "login",
        field: "overview",
    };
    assert_eq!(m.catalog.child_types(dest), ["Spec"]);
    let child = m.create_child(dest, "Spec", "Intro");
    assert!(m.catalog.child_types(dest).is_empty());
    p.types[0].children[0].name = "summary";
    let mut rename = Update::local(p.clone());
    rename.child_rename = Some(("Feature", "overview", "summary"));
    assert!(m.apply_types(rename, false));
    assert_eq!(m.catalog.members("login", "summary").next(), Some(child));
    p.types[0].children.clear();
    assert!(!m.apply_types(Update::local(p), false));
    assert_eq!(m.catalog.members("login", "summary").next(), Some(child));
}

#[test]
fn removal_checks_surviving_definitions_and_operation_signatures() {
    let mut m = workspace();
    let mut p = product(&m);
    let feature = &mut p.types[0];
    feature.fields.push(Field::new(
        Brief,
        "links",
        Kind::Array(&Kind::Map(&Kind::Entity("Spec"))),
    ));
    feature.children.push(ChildField {
        name: "specs",
        kind: Some("Spec"),
        named: false,
    });
    let mut local = definition("Report", vec![]);
    local.operations.push(Operation {
        name: "generate",
        arguments: vec![Field::new(Content, "input", Kind::Entity("Spec"))],
        result: Kind::Entity("Spec"),
    });
    assert!(m.apply_types(Update::local(package("Publishing", vec![local])), false));
    assert!(m.apply_types(Update::local(p.clone()), false));
    p.types.pop();
    let review = m.review(&Update::local(p));
    assert_eq!(review.blockers.len(), 4);
    assert!(
        review
            .blockers
            .iter()
            .any(|b| b.reason.contains("Report.generate return type"))
    );
    let mut p = product(&m);
    p.types[0].fields.pop();
    p.types[0].children.clear();
    p.types.pop();
    let mut update = Update::local(p);
    assert_eq!(m.review(&update).blockers.len(), 2);
    update
        .packages
        .push(package("Publishing", vec![definition("Report", vec![])]));
    assert!(m.apply_types(update, false));
    assert!(m.catalog.path("Spec").is_none());
}

fn install(m: &mut Inspector, external: bool, remove_feature: bool) -> Update {
    let mut product = product(m);
    product.source = Source::Git {
        repository: "shop",
        path: "Product",
        revision: "old",
    };
    let library = std::sync::Arc::make_mut(&mut m.catalog.library);
    library.packages[0] = product.clone();
    product.types[0].fields[0].name = "team";
    if remove_feature {
        product.types.remove(0);
    }
    product.types.push(definition(
        "Milestone",
        vec![Field::new(Content, "schedule", Kind::Entity("DateRange"))],
    ));
    let mut head = release("Product", "shop", product.types);
    head.renames.push(Rename {
        ty: "Feature",
        group: Content,
        from: "owner",
        to: "team",
    });
    library.marketplace = vec![
        head.clone(),
        release(
            "Calendar",
            "shop",
            vec![definition(
                "DateRange",
                vec![Field::new(Content, "start", Kind::Entity("Date"))],
            )],
        ),
        release(
            "Dates",
            if external { "elsewhere" } else { "shop" },
            vec![definition("Date", vec![])],
        ),
    ];
    library.install(&head)
}

#[test]
fn failed_updates_leave_the_package_and_all_dependencies_intact() {
    let mut m = workspace();
    let blocked = install(&mut m, false, true);
    let review = m.review(&blocked);
    assert_eq!(review.blockers.len(), 1);
    assert!(review.blockers[0].path.is_none());
    assert_eq!(review.blockers[0].reason, "2 entities still use Feature.");
    assert!(!m.apply_types(blocked, false));
    let external = install(&mut m, true, false);
    assert!(
        m.review(&external)
            .blockers
            .iter()
            .any(|i| i.reason.contains("Calendar requires Dates"))
    );
    assert!(!m.apply_types(external, false));
    assert_eq!(m.catalog.library.packages.len(), 1);
    assert_eq!(m.value("login", Content, "owner").unwrap(), "Identity");
    assert!(m.catalog.path("Milestone").is_none());
    let complete = install(&mut m, false, false);
    assert!(m.apply_types(complete, false));
    for name in ["Milestone", "DateRange", "Date"] {
        assert!(m.catalog.types().any(|ty| ty == name));
        assert!(m.catalog.path(name).is_some());
    }
    assert_eq!(m.value("login", Content, "team").unwrap(), "Identity");
    assert_eq!(
        m.catalog.reference_field("migration-plan", "login"),
        Some("team")
    );
}
