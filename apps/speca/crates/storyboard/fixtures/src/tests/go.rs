use super::{click, menu_for, open, reset};
use crate::{
    examples::View,
    project::{catalog, go::*},
};
use app::{
    entities::file_name,
    models::inspector::{
        Group::{Brief, Content},
        Inspector,
    },
};
use gpui::{TestAppContext, px, size};
use serde_json::json;
use std::collections::HashSet;

const STRUCT: &str = "Code/shop/internal/checkout/service.go/Service";
const PROCESS_PAYMENT: &str = "Code/shop/internal/checkout/payment.go/Service.processPayment";
const PAYMENT: &str = "Code/shop/internal/checkout/payment.go";
const TIMEOUT: &str = "Code/shop/internal/checkout/payment.go/PaymentTimeout";
const TIME: &str = "Go/time/time.go/Time";

#[test]
fn external_go_references_have_versions_and_only_workspace_usages() {
    let c = catalog();
    let mut model = Inspector::new(c.clone());
    let context = c.document(CONTEXT);
    assert_eq!(context.kind, "Go interface");
    assert!(
        !c.entries
            .iter()
            .any(|&p| c.document(c.key(p)).external_source.is_some())
    );
    assert!(model.value(CONTEXT, Brief, "Intent").is_none());
    assert!(
        model
            .details(PLACE_ORDER, true)
            .depends_on
            .iter()
            .any(|(doc, version)| doc.name == CONTEXT && *version == context.version)
    );
    let usages: HashSet<_> = model
        .details(CONTEXT, true)
        .used_by
        .into_iter()
        .map(|(doc, _)| doc.name)
        .collect();
    assert_eq!(
        usages,
        HashSet::from([
            PLACE_ORDER,
            PROCESS_PAYMENT,
            "Code/shop/internal/checkout/payment.go/PaymentGateway",
            "Code/shop/internal/checkout/service_test.go/mockGateway.Charge",
            "Code/shop/internal/payment/gateway.go/Gateway.Charge",
        ])
    );
    assert!(model.details(TIME, true).used_by.is_empty());
    let mut previous = context;
    previous.version -= 1;
    model.add(PLACE_ORDER, previous);
    assert!(model.details(PLACE_ORDER, true).outdated_reason.is_some());
    model.add(PLACE_ORDER, context);
    assert!(model.details(PLACE_ORDER, true).outdated_reason.is_none());
    model.change(CONTEXT, Content, "Name", json!("Updated"));
    model.remove(CONTEXT, TIME);
    model.set_autonomy(CONTEXT, 2);
    assert!(model.changed(CONTEXT, Content, "Name").is_none());
    let details = model.details(CONTEXT, true);
    assert_eq!(details.autonomy, 0);
    assert_eq!(details.depends_on[0].0.name, TIME);
}

#[gpui::test]
fn external_go_interface_is_read_only_and_links_back_to_usages(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(PLACE_ORDER));
    cx.simulate_resize(size(px(1120.), px(780.)));
    cx.run_until_parked();
    click(cx, "go-reference-Go/context/context.go/Context");
    for selector in [
        "external-source",
        "structured-go",
        "tab-Context",
        "relation-Go/time/time.go/Time",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    for selector in [
        "toggle-brief",
        "agent-autonomy",
        "add-dependency",
        "status-Fresh",
        "status-Invalid",
        "status-Outdated",
        "go-operation-implementations",
        "go-member-Go/context/context.go/Context/Deadline",
        "go-signature-Go/context/context.go/Context-0",
        "description-Go/context/context.go/Context/Deadline",
    ] {
        assert!(cx.debug_bounds(selector).is_none(), "{selector}");
    }
    click(cx, "go-copy");
    let copied = cx.read_from_clipboard().unwrap().text().unwrap();
    assert!(copied.starts_with("// Context carries"));
    assert!(copied.contains("type Context interface {"));
    assert!(copied.contains("Deadline() (deadline time.Time, ok bool)"));
    assert!(!copied.contains("func Background"));
    click(cx, "go-reference-Go/time/time.go/Time");
    assert!(cx.debug_bounds("entity-Go/time/time.go/Time").is_some());
    click(cx, "tab-Context");
    click(cx, "go-operation-find_usages");
    assert!(
        cx.debug_bounds("go-link-Usages-Go/context/context.go/Background")
            .is_none()
    );
    click(
        cx,
        "go-link-Usages-Code/shop/internal/checkout/service.go/Service.PlaceOrder",
    );
    assert!(cx.debug_bounds("toggle-brief").is_some());
    click(cx, "relation-Go/context/context.go/Context");
    click(
        cx,
        "relation-Code/shop/internal/checkout/payment.go/Service.processPayment",
    );
    assert!(
        cx.debug_bounds("go-reference-Go/context/context.go/WithTimeout")
            .is_some()
    );
    app.update(cx, |g, cx| reset(g, View::Entity(CONTEXT), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("external-source").is_some());
    assert!(cx.debug_bounds("tab-Context").is_none());
}

#[gpui::test]
fn external_go_parents_are_read_only(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Entity(CONTEXT));
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Go/context/context.go").is_some());
    assert!(cx.debug_bounds("go-operation-format").is_none());
    assert!(
        cx.debug_bounds("go-imports-Go/context/context.go-0")
            .is_none()
    );
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Go/context").is_some());
    assert!(cx.debug_bounds("go-operation-test").is_none());
    assert!(cx.debug_bounds("entity-parent").is_none());
    click(cx, "go-link-Declarations-Go/context/context.go/Context");
    assert!(
        cx.debug_bounds("entity-Go/context/context.go/Context")
            .is_some()
    );
}

#[gpui::test]
fn inspecting_go_source_keeps_links_but_disables_edits(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, View::Inspection { failed: false });
    root.update(cx, |g, cx| {
        app::views::window_layout::open_file(g, SERVICE, cx)
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("go-reference-Go/context").is_some());
    assert!(cx.debug_bounds("go-operation-format").is_none());
    assert!(
        cx.debug_bounds("go-imports-Code/shop/internal/checkout/service.go-0")
            .is_none()
    );
    menu_for(cx, "tree-item-local-delivery-estimates");
    click(cx, "menu-0-row-0");
    assert!(cx.debug_bounds("go-operation-format").is_some());
    assert!(
        cx.debug_bounds("go-imports-Code/shop/internal/checkout/service.go-0")
            .is_some()
    );
}

#[gpui::test]
fn workspace_reveals_external_imports_in_their_own_tree(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::GoShop);
    cx.simulate_resize(size(px(1150.), px(780.)));
    cx.run_until_parked();
    click(cx, "go-reference-Go/context");
    click(cx, "go-link-Declarations-Go/context/context.go/Context");
    let external = cx.debug_bounds("sidebar-files").unwrap();
    assert!(
        external.contains(
            &cx.debug_bounds("tree-item-Go/context/context.go/Context")
                .unwrap()
                .center()
        )
    );
    assert!(
        cx.debug_bounds("tree-item-Code/shop/internal/checkout/service.go")
            .is_some()
    );
    click(cx, "go-copy");
    // The fold button and declaration precede the first linked type.
    cx.simulate_keystrokes("tab tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("entity-Go/time/time.go/Time").is_some());
    let active = cx.debug_bounds("tab-Time").unwrap();
    assert!(active.right() <= cx.debug_bounds("new-tab").unwrap().left());
    click(cx, "Back");
    assert!(
        cx.debug_bounds("entity-Go/context/context.go/Context")
            .is_some()
    );
    click(cx, "tab-Context");
    cx.simulate_keystrokes("home");
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/service.go")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tab-service.go").unwrap().left()
            >= cx.debug_bounds("layout-tabs").unwrap().left()
    );
}

#[test]
fn go_code_package_covers_the_shop_and_resolves_dependencies() {
    let c = catalog();
    let mut ids = HashSet::new();
    for p in c.members("Entity types/Go code", "Types") {
        let kind = file_name(p);
        let ty = c.custom_type(kind).unwrap();
        assert_eq!(ty.package, "Go code");
        assert!(ids.insert(ty.id));
        assert!(
            c.entries.iter().any(|&p| c.kind(c.key(p)) == kind),
            "{kind}"
        );
    }
    assert_eq!(ids.len(), 15);
    let mut packages = 0;
    for &path in c.entries.iter().filter(|p| p.starts_with("Code/")) {
        let doc = c.document(c.key(path));
        assert!(
            doc.dependencies.contains(&c.key(c.parent(path).unwrap())),
            "{path}"
        );
        assert!(doc.dependencies.contains(&doc.kind), "{path}");
        for &dep in doc.dependencies {
            assert_ne!(c.kind(dep), "Unknown", "{path} depends on {dep}");
            assert_ne!(dep, doc.name);
        }
        if doc.kind == "Go package" {
            packages += 1;
            assert!(
                c.members(path, "Files")
                    .any(|file| file.ends_with("_test.go"))
            );
        }
    }
    assert!(!c.entries.iter().any(|path| path.ends_with("go.mod")));
    let inspector = Inspector::new(c.clone());
    assert_eq!(
        inspector.value(MODULE, Content, "Dependencies"),
        Some(&json!([]))
    );
    for &path in c.entries.iter().filter(|p| c.kind(p) == "Go source file") {
        assert!(
            inspector
                .value(path, Brief, "Intent")
                .and_then(|v| v.as_str())
                .is_some_and(|s| !s.is_empty()),
            "{path}"
        );
    }
    assert_eq!(packages, 6);
    assert_eq!(c.kind("Cart"), "Feature");
    assert_eq!(c.kind("Code/shop/internal/cart/cart.go/Cart"), "Go struct");
    for kind in ["Go import", "Go struct field", "Go interface method"] {
        assert!(c.custom_type(kind).is_none());
    }
    assert_eq!(c.members(SERVICE, "Imports").count(), 0);
    assert_eq!(
        inspector.value(SERVICE, Content, "Imports").unwrap()[2]["Path"],
        "shop/internal/cart"
    );
}

#[gpui::test]
fn module_dependencies_and_package_responsibilities(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(MODULE));
    click(cx, "editor-add-Dependencies");
    click(cx, "editor-item-Dependencies-0");
    cx.simulate_input("example.com/receipt v1.2.0");
    app.read_with(cx, |g, cx| {
        assert_eq!(
            g.session()
                .inspector
                .read(cx)
                .changed(MODULE, Content, "Dependencies"),
            Some(&json!(["example.com/receipt v1.2.0"]))
        );
    });
    click(cx, "go-link-Packages-Code/shop/internal/checkout");
    for row in [
        "go-link-Source files-Code/shop/internal/checkout/service.go",
        "go-link-Source files-Code/shop/internal/checkout/payment.go",
        "go-link-Source files-Code/shop/internal/checkout/validation.go",
        "go-link-Source files-Code/shop/internal/checkout/service_test.go",
        "go-link-Source files-Code/shop/internal/checkout/validation_test.go",
    ] {
        assert!(cx.debug_bounds(row).is_some(), "{row}");
    }
    click(
        cx,
        "go-link-Source files-Code/shop/internal/checkout/service.go",
    );
    assert!(cx.debug_bounds("structured-go").is_some());
    assert!(cx.debug_bounds("go-section-Outline").is_none());
    click(cx, "tab-shop");
    assert!(cx.debug_bounds("editor-item-Dependencies-0").is_some());
}

#[gpui::test]
fn keyboard_follows_the_package_link_in_source(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Entity(SERVICE));
    click(cx, "toggle-brief");
    click(cx, "toggle-brief");
    // Parent, format, copy, then the package name in the first line.
    cx.simulate_keystrokes("tab tab tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout")
            .is_some()
    );
}

#[gpui::test]
fn returning_from_a_method_call_keeps_the_source_position(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::GoShop);
    cx.simulate_resize(size(px(1250.), px(720.)));
    cx.run_until_parked();
    cx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(px(600.), px(320.)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-680.))),
        ..Default::default()
    });
    const CALL: &str = "go-reference-Code/shop/internal/checkout/payment.go/Service.processPayment";
    let position = cx.debug_bounds(CALL).unwrap();
    assert!(position.center().y < px(720.));
    click(cx, CALL);
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/payment.go/Service.processPayment")
            .is_some()
    );
    click(cx, "tab-service.go");
    assert_eq!(cx.debug_bounds(CALL), Some(position));
}

#[gpui::test]
fn source_edits_member_names_and_descriptions_and_follows_the_type(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(SERVICE));
    cx.simulate_resize(size(px(1000.), px(995.)));
    cx.run_until_parked();
    const DESCRIPTION: &str = "description-Code/shop/internal/checkout/service.go/Request/Cart";
    click(cx, "go-fold-23");
    assert!(cx.debug_bounds(DESCRIPTION).is_none());
    click(cx, "go-fold-23");
    click(cx, DESCRIPTION);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Products in this order");
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model
                .changed(
                    "Code/shop/internal/checkout/service.go/Request",
                    Content,
                    "Fields"
                )
                .unwrap()[2]["Description"],
            "Products in this order"
        );
        assert!(model.changed(SERVICE, Content, "Source").is_none());
    });
    click(cx, "go-fold-17");
    click(
        cx,
        "go-member-Code/shop/internal/checkout/service.go/Request/Cart",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/service.go")
            .is_some()
    );
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Basket");
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        let field = &model
            .value(
                "Code/shop/internal/checkout/service.go/Request",
                Content,
                "Fields",
            )
            .unwrap()[2];
        assert_eq!(field["Name"], "Basket");
        assert_eq!(field["Description"], "Products in this order");
        assert!(
            model
                .changed(SERVICE, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("Basket         cart.Cart")
        );
    });
    click(
        cx,
        "go-declaration-Code/shop/internal/checkout/service.go/Request",
    );
    assert!(
        cx.debug_bounds("go-member-Code/shop/internal/checkout/service.go/Request/Basket")
            .is_some()
    );
    assert!(cx.debug_bounds("unsaved-Request").is_some());
    assert!(cx.debug_bounds("unsaved-service.go").is_some());
    click(cx, "save-file");
    assert!(cx.debug_bounds("unsaved-Request").is_none());
    assert!(cx.debug_bounds("unsaved-service.go").is_none());
    click(cx, "tab-service.go");
    assert!(
        cx.debug_bounds("description-Code/shop/internal/checkout/service.go/Service/orders")
            .is_none()
    );
    click(cx, "go-reference-Code/shop/internal/cart/cart.go/Cart");
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/cart/cart.go/Cart")
            .is_some()
    );
    assert!(cx.debug_bounds("tab-Request").is_some());
    assert!(cx.debug_bounds("tab-Cart").is_some());
    click(cx, "tab-service.go");
    click(cx, "go-reference-Code/shop/internal/cart");
    assert!(cx.debug_bounds("entity-Code/shop/internal/cart").is_some());
}

#[gpui::test]
fn clearing_a_type_or_signature_keeps_its_inline_editor(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(SERVICE));
    cx.simulate_resize(size(px(1150.), px(1040.)));
    cx.run_until_parked();
    for (selector, replacement) in [
        (
            "go-type-Code/shop/internal/checkout/service.go/Request-1",
            "[]byte",
        ),
        (
            "go-signature-Code/shop/internal/checkout/service.go/OrderRepository-0",
            "(order orders.Order) error",
        ),
    ] {
        let pos = cx.debug_bounds(selector).unwrap().origin;
        cx.simulate_click(pos + gpui::point(px(3.), px(10.)), Default::default());
        cx.simulate_keystrokes("ctrl-a backspace");
        assert!(cx.debug_bounds("go-invalid").is_some());
        assert!(cx.debug_bounds(selector).is_some());
        for ch in replacement.chars() {
            cx.simulate_input(&ch.to_string());
        }
        assert!(cx.debug_bounds("go-invalid").is_none());
    }
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        let source = model
            .value(SERVICE, Content, "Source")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(source.contains("Email        []byte"));
        assert!(source.contains("Save(order orders.Order) error"));
    });
}

#[test]
fn implementations_belong_to_files_and_depend_on_receivers() {
    let c = catalog();
    assert_eq!(c.parent(PROCESS_PAYMENT), Some(PAYMENT));
    assert_eq!(c.parent(PLACE_ORDER), Some(SERVICE));
    assert!(c.document(PROCESS_PAYMENT).dependencies.contains(&STRUCT));
    assert!(
        c.document(PLACE_ORDER)
            .dependencies
            .contains(&"Payment rules")
    );
    assert!(c.document(RETRY_TEST).dependencies.contains(&PLACE_ORDER));
    let interface = "Code/shop/internal/checkout/payment.go/PaymentGateway";
    let state = Inspector::new(c.clone());
    for (owner, collection, expected) in [
        (STRUCT, "Fields", vec!["orders", "payments", "notifier"]),
        (interface, "Methods", vec!["Charge", "Refund"]),
    ] {
        assert!(c.schema(c.kind(owner)).children.is_empty());
        assert_eq!(c.members(owner, collection).count(), 0);
        let items = state
            .value(owner, Content, collection)
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(
            items
                .iter()
                .map(|member| member["Name"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
    }
    assert!(
        state
            .details(STRUCT, true)
            .used_by
            .iter()
            .any(|(doc, _)| doc.name == PROCESS_PAYMENT)
    );
}

#[gpui::test]
fn doc_comment_and_expanded_brief_edit_the_same_value(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(SERVICE));
    cx.simulate_resize(size(px(1000.), px(840.)));
    cx.run_until_parked();
    let inspector = app.read_with(cx, |g, _| g.session().inspector.clone());
    click(
        cx,
        "description-Code/shop/internal/checkout/service.go/Service",
    );
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Service places and cancels orders.");
    inspector.read_with(cx, |model, _| {
        assert_eq!(
            model.value(STRUCT, Brief, "Intent"),
            Some(&json!("Service places and cancels orders."))
        );
        assert!(
            model
                .value(SERVICE, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("// Service places and cancels orders.\ntype Service struct {")
        );
    });
    click(
        cx,
        "go-declaration-Code/shop/internal/checkout/service.go/Service",
    );
    click(cx, "toggle-brief");
    click(cx, "field-Intent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Service handles guest checkout.");
    inspector.read_with(cx, |model, _| {
        assert_eq!(
            model.value(STRUCT, Brief, "Intent"),
            Some(&json!("Service handles guest checkout."))
        );
        assert!(
            model
                .value(SERVICE, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("// Service handles guest checkout.\ntype Service struct {")
        );
    });
}

#[gpui::test]
fn function_tabs_are_editable_and_keep_symbol_navigation(cx: &mut TestAppContext) {
    const NEW: &str = "Code/shop/internal/checkout/service.go/NewService";
    let (app, cx) = open(cx, View::Entity(NEW));
    assert!(cx.debug_bounds("structured-go").is_some());
    assert!(
        cx.debug_bounds("go-reference-Code/shop/internal/checkout/payment.go/PaymentGateway")
            .is_some()
    );
    assert!(
        cx.debug_bounds("go-declaration-Code/shop/internal/checkout/service.go/Service.PlaceOrder")
            .is_none()
    );
    assert!(cx.debug_bounds("edit-source").is_none());
    click(
        cx,
        "description-Code/shop/internal/checkout/service.go/NewService",
    );
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("NewService connects the order store.");
    for (selector, value) in [
        (
            "go-signature-Code/shop/internal/checkout/service.go/NewService-0",
            "(store OrderRepository, gateway PaymentGateway, email Notifier) *Service",
        ),
        (
            "go-body-Code/shop/internal/checkout/service.go/NewService-0",
            "    // Wire the dependencies.\n    return &Service{orders: store, payments: gateway, notifier: email}",
        ),
    ] {
        let bounds = cx.debug_bounds(selector).unwrap();
        cx.simulate_click(
            bounds.origin + gpui::point(px(3.), px(10.)),
            Default::default(),
        );
        cx.simulate_keystrokes("ctrl-a");
        cx.simulate_input(value);
    }
    assert!(cx.debug_bounds("structured-go").is_some());
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.value(NEW, Brief, "Intent"),
            Some(&json!("NewService connects the order store."))
        );
        assert_eq!(
            model.value(NEW, Content, "Parameters").unwrap()[0],
            "store OrderRepository"
        );
        let file = model
            .value(SERVICE, Content, "Source")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(file.contains("// Wire the dependencies."));
        assert!(file.contains("orders: store"));
        assert!(file.contains("func (s *Service) PlaceOrder"));
    });
    click(
        cx,
        "go-reference-Code/shop/internal/checkout/payment.go/PaymentGateway",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/payment.go/PaymentGateway")
            .is_some()
    );
    click(
        cx,
        "description-Code/shop/internal/checkout/payment.go/PaymentGateway/Charge",
    );
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Charge the saved card");
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model
                .changed(
                    "Code/shop/internal/checkout/payment.go/PaymentGateway",
                    Content,
                    "Methods"
                )
                .unwrap()[0]["Description"],
            "Charge the saved card"
        );
    });
}

#[gpui::test]
fn go_shop_navigates_between_the_receiver_and_declaring_files(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::GoShop);
    cx.simulate_resize(size(px(1400.), px(1240.)));
    cx.run_until_parked();
    let panel = cx.debug_bounds("right-sidebar").unwrap();
    assert!(cx.debug_bounds("sidebar-extension").is_none());
    let actions = cx.debug_bounds("go-actions").unwrap();
    assert!(actions.right() <= panel.left());
    assert!(actions.contains(&cx.debug_bounds("go-operation-format").unwrap().center()));
    assert!(cx.debug_bounds("extension-placeholder").is_none());
    click(
        cx,
        "go-declaration-Code/shop/internal/checkout/service.go/Service.PlaceOrder",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/service.go/Service.PlaceOrder")
            .is_some()
    );
    click(
        cx,
        "go-link-Receiver-Code/shop/internal/checkout/service.go/Service",
    );
    assert!(panel.contains(&cx.debug_bounds("go-section-Methods").unwrap().center()));
    click(
        cx,
        "go-link-Methods-Code/shop/internal/checkout/payment.go/Service.processPayment",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/payment.go/Service.processPayment")
            .is_some()
    );
    click(cx, "entity-parent");
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/payment.go")
            .is_some()
    );
    click(
        cx,
        "go-declaration-Code/shop/internal/checkout/payment.go/PaymentGateway",
    );
    click(cx, "go-operation-implementations");
    assert!(cx.debug_bounds("result-1").is_some());
    assert!(cx.debug_bounds("go-console-toggle").is_none());
    click(
        cx,
        "go-link-Implementations-Code/shop/internal/payment/gateway.go/Gateway",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/payment/gateway.go/Gateway")
            .is_some()
    );
    click(
        cx,
        "go-link-Implements-Code/shop/internal/checkout/payment.go/PaymentGateway",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/payment.go/PaymentGateway")
            .is_some()
    );
}

#[gpui::test]
fn go_edit_updates_the_file_and_symbol_then_resets(cx: &mut TestAppContext) {
    let view = View::Entity(TIMEOUT);
    let (app, cx) = open(cx, view);
    let inspector = app.read_with(cx, |g, _| g.session().inspector.clone());
    const VALUE: &str = "go-value-Code/shop/internal/checkout/payment.go/PaymentTimeout-0";
    click(cx, VALUE);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("5 *");
    assert!(cx.debug_bounds("go-invalid").is_some());
    assert!(cx.debug_bounds("save-file").is_some());
    inspector.read_with(cx, |model, _| {
        assert_eq!(model.changed(PAYMENT, Content, "Source"), None)
    });
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("go-invalid").is_none());
    assert!(cx.debug_bounds("save-file").is_none());
    click(cx, VALUE);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("5 * time.Second");
    assert!(cx.debug_bounds("go-invalid").is_none());
    assert!(cx.debug_bounds("structured-go").is_some());
    inspector.read_with(cx, |model, _| {
        assert_eq!(
            model.changed(TIMEOUT, Content, "Expression"),
            Some(&json!("5 * time.Second"))
        );
        let file = model
            .changed(PAYMENT, Content, "Source")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(file.contains("const PaymentTimeout = 5 * time.Second"));
        assert!(file.contains("func (s *Service) processPayment"));
        assert!(
            model
                .details(PROCESS_PAYMENT, true)
                .outdated_reason
                .is_some()
        );
    });
    app.update(cx, |g, cx| reset(g, view, cx));
    cx.run_until_parked();
    app.read_with(cx, |g, cx| {
        assert_eq!(
            g.session()
                .inspector
                .read(cx)
                .changed(PAYMENT, Content, "Source"),
            None
        );
    });
}

#[gpui::test]
fn package_layers_cover_private_and_test_declarations_and_peek_independently(
    cx: &mut TestAppContext,
) {
    let view = View::Entity(CHECKOUT);
    let (app, cx) = open(cx, view);
    cx.simulate_resize(size(px(1070.), px(1150.)));
    cx.run_until_parked();
    const METHOD: &str = "go-peek-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const OPEN: &str = "go-open-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const LOGIC: &str = "go-logic-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const METHOD_SIGNATURE: &str =
        "go-signature-Code/shop/internal/checkout/service.go/Service.PlaceOrder-0";
    const METHOD_BODY: &str = "go-body-Code/shop/internal/checkout/service.go/Service.PlaceOrder-0";
    const NEW_BODY: &str = "go-body-Code/shop/internal/checkout/service.go/NewService-0";
    const FIELD: &str = "go-member-Code/shop/internal/checkout/service.go/Request/Email";
    for selector in [
        "go-peek-Code/shop/internal/checkout/payment.go/Service.processPayment",
        "go-peek-Code/shop/internal/checkout/service_test.go/mockGateway",
        "go-peek-Code/shop/internal/checkout/service_test.go/TestGuestCheckout",
        "go-peek-Code/shop/internal/checkout/validation_test.go/FuzzValidateEmail",
        "description-Code/shop/internal/checkout/service.go/Service.PlaceOrder",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_none());
    click(cx, METHOD);
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_some());
    assert!(cx.debug_bounds(METHOD_BODY).is_none());
    assert!(cx.debug_bounds(FIELD).is_none());
    let gutter = cx.debug_bounds(LOGIC).unwrap();
    let signature = cx.debug_bounds(METHOD_SIGNATURE).unwrap();
    assert!(gutter.right() < signature.left());
    click(
        cx,
        "go-declaration-Code/shop/internal/checkout/service.go/Service.PlaceOrder",
    );
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/service.go/Service.PlaceOrder")
            .is_some()
    );
    click(cx, "tab-checkout");
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_some());
    assert!(cx.debug_bounds(METHOD_BODY).is_none());
    click(cx, LOGIC);
    assert!(cx.debug_bounds(METHOD_BODY).is_some());
    assert!(cx.debug_bounds(NEW_BODY).is_none());
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout")
            .is_some()
    );
    let pos = cx.debug_bounds(METHOD_BODY).unwrap().origin;
    cx.simulate_click(pos + gpui::point(px(7.), px(10.)), Default::default());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("    return orders.Order{}, nil");
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.value(PLACE_ORDER, Content, "Body"),
            Some(&json!("{\n    return orders.Order{}, nil\n}"))
        );
    });
    click(cx, OPEN);
    assert!(
        cx.debug_bounds("entity-Code/shop/internal/checkout/service.go/Service.PlaceOrder")
            .is_some()
    );
    click(cx, "tab-checkout");
    assert!(cx.debug_bounds(METHOD_BODY).is_some());
    click(cx, METHOD);
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_none());
    click(cx, "tab-1");
    assert!(cx.debug_bounds(FIELD).is_some());
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_some());
    assert!(cx.debug_bounds(METHOD_BODY).is_none());
    assert!(
        cx.debug_bounds("go-value-Code/shop/internal/checkout/payment.go/PaymentTimeout-0")
            .is_some()
    );
    assert!(
        cx.debug_bounds("go-member-Code/shop/internal/checkout/payment.go/PaymentGateway/Charge")
            .is_some()
    );
    click(cx, "tab-2");
    assert!(cx.debug_bounds(METHOD_BODY).is_some());
    assert!(cx.debug_bounds(NEW_BODY).is_some());
    click(cx, "tab-0");
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_none());
    assert!(cx.debug_bounds(NEW_BODY).is_none());
    click(cx, "go-group-Code/shop/internal/checkout/service.go");
    assert!(cx.debug_bounds(METHOD).is_none());
    app.update(cx, |g, cx| reset(g, view, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds(METHOD).is_some());
    assert!(cx.debug_bounds(METHOD_SIGNATURE).is_none());
}

#[gpui::test]
fn filtering_a_package_reveals_matches_and_restores_folds(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Entity(CHECKOUT));
    const FILE: &str = "go-group-Code/shop/internal/checkout/service.go";
    const METHOD: &str = "go-peek-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const DETAIL: &str = "go-detail-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const OTHER: &str = "go-peek-Code/shop/internal/checkout/service.go/Service.CancelOrder";
    const PAYMENT_FILE: &str = "go-group-Code/shop/internal/checkout/payment.go";
    click(cx, METHOD);
    click(cx, FILE);
    assert!(cx.debug_bounds(DETAIL).is_none());
    click(cx, "go-filter");
    cx.simulate_input("SERVICE.placeOrder");
    assert!(cx.debug_bounds(DETAIL).is_some());
    assert!(cx.debug_bounds(OTHER).is_none());
    assert!(cx.debug_bounds(PAYMENT_FILE).is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds(METHOD).is_none());
    assert!(cx.debug_bounds(PAYMENT_FILE).is_some());
    click(cx, "go-filter");
    cx.simulate_input("service.go");
    assert!(cx.debug_bounds(OTHER).is_some());
    assert!(cx.debug_bounds(PAYMENT_FILE).is_none());
    cx.simulate_input("x");
    assert!(cx.debug_bounds("go-no-matches").is_some());
    click(cx, "go-filter-clear");
    assert!(cx.debug_bounds("go-no-matches").is_none());
    click(cx, FILE);
    assert!(cx.debug_bounds(DETAIL).is_some());
    assert!(cx.debug_bounds(OTHER).is_some());
}

#[gpui::test]
fn wide_signatures_scroll_independently_of_the_package(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Entity(CHECKOUT));
    cx.simulate_resize(size(px(750.), px(840.)));
    cx.run_until_parked();
    const METHOD: &str = "go-peek-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const LOGIC: &str = "go-logic-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    const NAME: &str = "go-declaration-Code/shop/internal/checkout/service.go/Service.PlaceOrder";
    click(cx, METHOD);
    let original = cx.debug_bounds(NAME).unwrap();
    cx.simulate_mouse_move(original.center(), None, Default::default());
    cx.run_until_parked();
    let track = cx.debug_bounds("scrollbar").unwrap();
    assert!(track.top() >= original.bottom());
    cx.simulate_click(
        gpui::point(track.right() - px(8.), track.center().y),
        Default::default(),
    );
    let shifted = cx.debug_bounds(NAME).unwrap();
    assert!(shifted.left() < original.left());
    assert_eq!(shifted.top(), original.top());
    cx.simulate_click(
        gpui::point(track.left() + px(8.), track.center().y),
        Default::default(),
    );
    assert_eq!(cx.debug_bounds(NAME), Some(original));
    let before = cx.debug_bounds(LOGIC).unwrap();
    cx.simulate_event(gpui::ScrollEvent {
        position: original.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-90.))),
        ..Default::default()
    });
    let after = cx.debug_bounds(LOGIC).unwrap();
    assert_eq!(after.left(), before.left());
    assert!(after.top() < before.top());
}

#[gpui::test]
fn package_briefs_wrap_and_stay_editable_beside_the_code(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(CHECKOUT));
    const BRIEF: &str = "description-Code/shop/internal/checkout/service.go/Service";
    const NAME: &str = "go-peek-Code/shop/internal/checkout/service.go/Service";
    const FIELD: &str = "go-member-Code/shop/internal/checkout/service.go/Service/orders";
    const NOTES: &str = "description-Code/shop/internal/checkout/service.go/Service/orders";
    cx.simulate_resize(size(px(1150.), px(840.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds(NAME).unwrap().right() <= cx.debug_bounds(BRIEF).unwrap().left());
    cx.simulate_resize(size(px(750.), px(840.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds(NAME).unwrap().bottom() <= cx.debug_bounds(BRIEF).unwrap().top());
    click(cx, NAME);
    assert!(cx.debug_bounds(FIELD).unwrap().bottom() <= cx.debug_bounds(NOTES).unwrap().top());
    click(cx, BRIEF);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Service runs checkout.");
    app.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.value(STRUCT, Brief, "Intent"),
            Some(&json!("Service runs checkout."))
        );
        assert!(
            model
                .value(SERVICE, Content, "Source")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("// Service runs checkout.\ntype Service struct {")
        );
    });
    click(cx, "tab-0");
    assert!(cx.debug_bounds(FIELD).is_none());
    assert!(cx.debug_bounds(BRIEF).is_some());
}

#[gpui::test]
fn go_package_and_individual_tests_have_independent_outputs(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Entity(CHECKOUT));
    cx.simulate_resize(size(px(1100.), px(890.)));
    cx.run_until_parked();
    click(cx, "go-operation-test");
    assert!(cx.debug_bounds("go-output").is_some());
    assert!(cx.debug_bounds("tab-Tests #1").is_some());
    assert!(cx.debug_bounds("table-header-go-results-Status").is_some());
    assert!(
        cx.debug_bounds("table-header-go-results-Duration")
            .is_some()
    );
    const GUEST: &str =
        "go-link-Tests-Code/shop/internal/checkout/service_test.go/TestGuestCheckout";
    assert!(cx.debug_bounds(GUEST).is_some());
    assert!(
        cx.debug_bounds(
            "go-link-Tests-Code/shop/internal/checkout/service_test.go/BenchmarkPlaceOrder"
        )
        .is_none()
    );
    click(cx, "go-console-toggle");
    assert!(cx.debug_bounds("go-console-log").is_some());
    click(
        cx,
        "go-link-Tests-Code/shop/internal/checkout/service_test.go/TestRetryDoesNotChargeTwice",
    );
    assert!(cx.debug_bounds("go-output").is_none());
    click(cx, "go-operation-test");
    assert!(cx.debug_bounds("tab-Test #2").is_some());
    assert!(
        cx.debug_bounds(
            "go-link-Test-Code/shop/internal/checkout/service_test.go/TestRetryDoesNotChargeTwice"
        )
        .is_some()
    );
    assert!(
        cx.debug_bounds(
            "go-link-Test-Code/shop/internal/checkout/service_test.go/TestGuestCheckout"
        )
        .is_none()
    );
    click(cx, "go-rerun");
    assert!(cx.debug_bounds("result-3").is_some());
    click(cx, "close-Test #3");
    assert!(cx.debug_bounds("result-2").is_some());
    click(cx, "tab-Tests #1");
    assert!(cx.debug_bounds(GUEST).is_some());
    assert!(cx.debug_bounds("go-console-log").is_some());
    click(cx, "go-result-source");
    assert!(cx.debug_bounds("go-layers").is_some());
}

#[gpui::test]
fn module_build_lists_packages_and_keeps_source_tabs(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, View::Entity(MODULE));
    click(cx, "go-operation-build");
    assert!(cx.debug_bounds("tab-Build #1").is_some());
    assert!(
        cx.debug_bounds("go-link-Build-Code/shop/cmd/shop")
            .is_some()
    );
    click(cx, "go-link-Build-Code/shop/internal/checkout");
    assert!(cx.debug_bounds("go-layers").is_some());
    click(cx, "go-operation-build");
    assert!(cx.debug_bounds("result-2").is_some());
    assert!(
        cx.debug_bounds("go-link-Build-Code/shop/cmd/shop")
            .is_none()
    );
    assert!(
        cx.debug_bounds("go-link-Build-Code/shop/internal/checkout")
            .is_some()
    );
    click(cx, "close-Build #2");
    assert!(cx.debug_bounds("go-layers").is_some());
    app.update(cx, |g, cx| reset(g, View::Entity(MODULE), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("tab-Build #1").is_none());
}
