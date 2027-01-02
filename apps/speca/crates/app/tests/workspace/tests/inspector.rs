use crate::project::catalog;
use app::models::inspector::{Group, Inspector};
use serde_json::Value;

#[test]
fn field_dependencies_track_only_the_field_and_record_the_version_read_by_refresh() {
    use app::models::inspector::refresh::{Outcome, Report};

    let mut model =
        Inspector::new(catalog().with_field_references(&["Orders"], "Checkout", "Labels", 0xf821));
    let reason = |model: &Inspector| model.details("Orders", true).outdated_reason;
    model.change("Checkout", Group::Content, "Summary", "New summary".into());
    assert_eq!(reason(&model), None);
    let edit_labels = |model: &mut Inspector, label| {
        model.change(
            "Checkout",
            Group::Content,
            "Labels",
            serde_json::json!({"guest": label}),
        );
    };
    edit_labels(&mut model, "Guest checkout");
    assert_eq!(
        reason(&model).as_deref(),
        Some("Checkout.Labels changed from @f821 to @f822.")
    );
    model.revert("Checkout", Group::Content, "Labels");
    assert_eq!(reason(&model), None);

    edit_labels(&mut model, "Guest checkout");
    model.save("Checkout");
    let request = model.begin_refresh("Orders").unwrap();
    assert!(request.dependencies.contains(&("Checkout", 0xf822)));
    model.change(
        "Checkout",
        Group::Content,
        "Summary",
        "Another change".into(),
    );
    model.finish_refresh("Orders", Outcome::Success(Report::default()));
    model.approve_refresh("Orders", false);
    assert_eq!(reason(&model), None);
    edit_labels(&mut model, "Continue without an account");
    assert_eq!(
        reason(&model).as_deref(),
        Some("Checkout.Labels changed from @f822 to @f823.")
    );

    model.remove("Orders", "Checkout");
    model.add("Orders", model.details("Checkout", true).document);
    assert!(
        model
            .details("Checkout", true)
            .used_by
            .iter()
            .any(|(doc, version)| { doc.name == "Orders" && *version == 0xf823 })
    );
}

#[test]
fn removing_a_dependency_changes_the_outdated_reason() {
    let mut inspector = Inspector::new(catalog());
    let name = "Payment form";
    let before = inspector.details(name, true);
    assert_eq!(
        before.outdated_reason.as_deref(),
        Some("Checkout changed from @c4e7 to @d982.")
    );
    inspector.remove(name, "Checkout");
    let after = inspector.details(name, true);
    assert_eq!(
        after.outdated_reason.as_deref(),
        Some("Dependencies have changed since the last refresh.")
    );
    assert_eq!(
        after
            .depends_on
            .iter()
            .map(|(doc, _)| doc.name)
            .collect::<Vec<_>>(),
        ["Design", "Screen"]
    );
    inspector.remove(name, "Design");
    inspector.remove(name, "Screen");
    assert!(inspector.details(name, true).depends_on.is_empty());
}

#[test]
fn brief_edits_affect_freshness_while_content_changes_the_revision() {
    let mut inspector = Inspector::new(catalog());
    assert_eq!(inspector.catalog().kind("Cart"), "Feature");
    assert_eq!(inspector.changed("Cart", Group::Content, "Summary"), None);
    inspector.change("Cart", Group::Content, "Summary", "U".into());
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c13);
    inspector.change("Cart", Group::Content, "Summary", "Updated".into());
    assert_eq!(
        inspector.changed("Cart", Group::Content, "Summary"),
        Some(&Value::from("Updated"))
    );
    assert_eq!(inspector.details("Cart", true).outdated_reason, None);
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c13);
    assert_eq!(
        inspector
            .details("Checkout", true)
            .outdated_reason
            .as_deref(),
        Some("Cart changed from @3c12 to @3c13.")
    );
    assert_eq!(inspector.details("Orders", true).outdated_reason, None);
    inspector.remove("Checkout", "Cart");
    let cart = inspector.details("Cart", true).document;
    inspector.add("Checkout", cart);
    inspector.change("Cart", Group::Content, "Summary", "Updated again".into());
    assert_eq!(
        inspector
            .details("Checkout", true)
            .outdated_reason
            .as_deref(),
        Some("Cart changed from @3c13 to @3c14.")
    );

    inspector.revert("Cart", Group::Content, "Summary");
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c12);

    inspector.change(
        "Orders",
        Group::Brief,
        "Intent",
        "Include guest orders.".into(),
    );
    assert!(inspector.details("Orders", true).outdated_reason.is_some());
    assert_eq!(inspector.details("Orders", true).document.version, 0x07bf);
    assert_eq!(inspector.details("Refunds", true).outdated_reason, None);
}

#[test]
fn matching_field_names_in_each_group_keep_separate_values_and_revisions() {
    let mut inspector = Inspector::new(catalog());
    inspector.change("Cart", Group::Brief, "Options", Value::Null);
    assert!(inspector.details("Cart", true).outdated_reason.is_some());
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c12);
    assert_eq!(inspector.changed("Cart", Group::Content, "Options"), None);

    let options = serde_json::json!({"gift": true, "quantities": [1, 2]});
    inspector.change("Cart", Group::Content, "Options", options.clone());
    inspector.change("Cart", Group::Content, "Options", options.clone());
    assert_eq!(
        inspector.changed("Cart", Group::Brief, "Options"),
        Some(&Value::Null)
    );
    assert_eq!(
        inspector.changed("Cart", Group::Content, "Options"),
        Some(&options)
    );
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c13);
    assert_eq!(inspector.changed("Orders", Group::Content, "Options"), None);
}

#[test]
fn edits_follow_their_document_and_update_reverse_references() {
    let mut inspector = Inspector::new(catalog());
    let payment_version = |state: &Inspector| {
        state
            .details("Checkout", true)
            .used_by
            .into_iter()
            .find(|(doc, _)| doc.name == "Payment form")
            .map(|(_, version)| version)
    };
    assert_eq!(payment_version(&inspector), Some(0xc4e7));
    inspector.set_autonomy("Payment form", 2);
    inspector.remove("Payment form", "Checkout");
    assert_eq!(payment_version(&inspector), None);
    let checkout = inspector.details("Checkout", true);
    assert_eq!(checkout.autonomy, 0);
    assert!(checkout.used_by.iter().any(|(doc, _)| doc.name == "Orders"));
    inspector.add("Payment form", checkout.document);
    assert_eq!(payment_version(&inspector), Some(0xd982));
    assert_eq!(inspector.details("Payment form", true).autonomy, 2);
}
