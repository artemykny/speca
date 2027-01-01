use super::*;
use crate::models::{
    fields::{ChildField, Schema},
    inspector::{Document, Group},
};

const CHECKOUT: Name = "Product/Checkout";
const GUEST: Name = "Product/Checkout/Guest checkout";
const CART: Destination = Destination {
    parent: "Product/Cart",
    field: "Steps",
};
const ORDERS: Destination = Destination {
    parent: "Product/Orders",
    field: "Steps",
};
const PRODUCT: Destination = Destination {
    parent: "Product/",
    field: "Items",
};

fn shop() -> Inspector {
    const SCHEMAS: &[Schema] = &[
        Schema {
            name: "Folder",
            fields: &[],
            children: &[ChildField {
                named: false,
                name: "Items",
                kind: None,
            }],
        },
        Schema {
            name: "Feature",
            fields: &[],
            children: &[ChildField {
                named: false,
                name: "Steps",
                kind: Some("Specification"),
            }],
        },
        Schema {
            name: "Specification",
            fields: &[],
            children: &[],
        },
        Schema {
            name: "Component",
            fields: &[Field::new(Group::Brief, "Feature", Kind::Entity("Feature"))],
            children: &[],
        },
    ];
    let paths = [
        "Product/",
        CHECKOUT,
        GUEST,
        CART.parent,
        ORDERS.parent,
        "Archive/",
        "Receipt",
        "Card selector",
        "brief.md",
    ];
    let doc = |name, kind, dependencies| Document {
        name,
        kind,
        version: 3,
        child_field: "Items",
        dependencies,
        ..Document::default()
    };
    let docs = [
        doc("Product", "Folder", &[]),
        doc("Checkout", "Feature", &["Product"]),
        doc("Guest checkout", "Specification", &["Checkout"]).in_field("Steps"),
        doc("Cart", "Feature", &["Product"]),
        doc("Orders", "Feature", &["Product", "Guest checkout"]),
        doc("Archive", "Folder", &[]),
        doc("Receipt", "Feature", &["Checkout"]),
        doc("Card selector", "Component", &[]),
        doc("brief.md", "Brief", &[]),
        doc("Specification", "Entity type", &[]),
    ];
    Inspector::new(
        Catalog::new(&paths, &docs, SCHEMAS, []).with_field_references(
            &["Orders"],
            "Guest checkout",
            "Body",
            2,
        ),
    )
}

#[test]
fn field_values_are_listed_before_deletion_and_cleared_only_by_default() {
    for keep in [false, true] {
        let mut model = shop();
        model.change("Card selector", Group::Brief, "Feature", "Checkout".into());
        model.rename_child(CHECKOUT, "Payment");
        let references = model.incoming(&[CHECKOUT]);
        let link = references
            .iter()
            .find(|r| r.owner == "Card selector")
            .unwrap();
        assert_eq!(link.source.unwrap().name, "Feature");
        assert_eq!(model.catalog.label(link.target), "Payment");
        model.delete_child(CHECKOUT, keep);
        let value = model
            .value("Card selector", Group::Brief, "Feature")
            .unwrap();
        assert_eq!(value.as_str(), keep.then_some("Checkout"));
    }
}

#[test]
fn creating_in_an_empty_collection_fixes_the_type_and_keeps_other_branches_intact() {
    let mut model = shop();
    let original = model.catalog.clone();
    assert_eq!(original.child_types(CART), ["Specification"]);
    assert!(original.child_types(PRODUCT).contains(&"Feature"));
    let path = model.create_child(CART, "Specification", "Review total");
    assert_eq!(
        model
            .catalog
            .members(CART.parent, "Steps")
            .collect::<Vec<_>>(),
        [path]
    );
    assert_eq!(
        model.catalog.display_path(path),
        "Product/Cart/Review total"
    );
    assert_eq!(model.catalog.kind(model.catalog.key(path)), "Specification");
    assert!(
        model
            .catalog
            .name_error(CART.parent, None, "Review total")
            .is_some()
    );
    assert!(original.children(CART.parent).next().is_none());
    assert!(model.dependencies(path).any(|p| p == "Cart"));
    assert!(model.dependencies(path).any(|p| p == "Specification"));
}

#[test]
fn applying_other_files_preserves_created_and_moved_children() {
    let mut model = shop();
    let source = model.catalog.clone();
    let first = model.create_child(CART, "Specification", "Pickup");
    model.rename_child(CART.parent, "Basket");
    assert!(model.move_child(GUEST, CART));
    model.catalog = model
        .catalog
        .with_files_from(&source, &HashSet::from(["Receipt"]));
    assert_eq!(
        model.catalog.display_path(GUEST),
        "Product/Basket/Guest checkout"
    );
    assert_eq!(model.catalog.display_path(first), "Product/Basket/Pickup");
    let second = model.create_child(CART, "Specification", "Shipping");
    assert_ne!(first, second);
    assert_eq!(
        model.catalog.children(CART.parent).collect::<Vec<_>>(),
        [first, GUEST, second]
    );
}

#[test]
fn rename_and_move_preserve_identity_edits_and_references() {
    let mut model = shop();
    let guest = model.catalog.key(GUEST);
    model.change(guest, Group::Content, "Body", "In progress".into());
    let version = model.details(guest, true).document.version;
    model.rename_child(CHECKOUT, "Payment");
    assert_eq!(
        model.catalog.display_path(GUEST),
        "Product/Payment/Guest checkout"
    );
    model.rename_child(GUEST, "Guest payment");
    model.set_autonomy("Cart", 2);
    assert!(model.move_child(GUEST, CART));
    assert_eq!(
        model.catalog.display_path(GUEST),
        "Product/Cart/Guest payment"
    );
    assert_eq!(model.catalog.path(guest), Some(GUEST));
    assert_eq!(model.details(guest, true).document.version, version);
    assert_eq!(
        model.value(guest, Group::Content, "Body").unwrap(),
        "In progress"
    );
    assert_eq!(model.dependencies(guest).collect::<Vec<_>>(), ["Cart"]);
    assert!(model.independent(guest));
    assert!(model.details(guest, true).outdated_reason.is_some());
    assert_eq!(model.incoming(&[GUEST])[0].field, Some("Body"));
    assert!(model.catalog.children(CHECKOUT).next().is_none());
    assert_eq!(model.catalog.children(CART.parent).next(), Some(GUEST));
}

#[test]
fn moving_a_subtree_updates_inherited_autonomy_but_preserves_overrides() {
    for (setting, independent) in [(0, true), (1, false)] {
        let mut model = shop();
        model.set_autonomy("Archive", 2);
        model.set_autonomy("Checkout", setting);
        assert!(model.move_child(
            CHECKOUT,
            Destination {
                parent: "Archive/",
                field: "Items"
            }
        ));
        assert_eq!(model.independent("Guest checkout"), independent);
        assert_eq!(
            model.catalog.display_path(GUEST),
            "Archive/Checkout/Guest checkout"
        );
        assert!(model.details("Checkout", true).outdated_reason.is_some());
        assert_eq!(
            model.catalog.subtree("Archive/"),
            ["Archive/", CHECKOUT, GUEST]
        );
    }
}

#[test]
fn blocked_moves_show_the_cycle_without_changing_the_parent_or_freshness() {
    let mut model = shop();
    assert_eq!(
        model.move_error(GUEST, ORDERS).unwrap(),
        "Dependency cycle: Guest checkout → Orders → Guest checkout.Body"
    );
    model.add("Cart", model.catalog.document("Orders"));
    assert_eq!(
        model.move_error(GUEST, CART).unwrap(),
        "Dependency cycle: Guest checkout → Cart → Orders → Guest checkout.Body"
    );
    assert!(!model.move_child(GUEST, CART));
    assert!(!model.move_child(GUEST, ORDERS));
    assert_eq!(model.catalog.parent(GUEST), Some(CHECKOUT));
    assert!(
        model
            .details("Guest checkout", true)
            .outdated_reason
            .is_none()
    );
}

#[test]
fn deletion_excludes_internal_links_and_handles_entity_and_field_references_together() {
    for keep in [false, true] {
        let mut model = shop();
        let incoming = model.incoming(&model.catalog.subtree(CHECKOUT));
        assert_eq!(incoming.len(), 2);
        assert_eq!(incoming[0].owner, "Orders");
        assert_eq!(incoming[0].field, Some("Body"));
        assert_eq!(incoming[1].owner, "Receipt");
        model.delete_child(CHECKOUT, keep);
        assert!(model.catalog.path("Checkout").is_none());
        assert!(model.catalog.path("Guest checkout").is_none());
        assert!(!model.catalog.children("Product/").any(|p| p == CHECKOUT));
        for owner in ["Orders", "Receipt"] {
            assert_eq!(model.entity_problem(owner).is_some(), keep);
            assert_eq!(
                model
                    .dependencies(owner)
                    .any(|k| model.catalog.kind(k) == "Unknown"),
                keep
            );
        }
    }
}
