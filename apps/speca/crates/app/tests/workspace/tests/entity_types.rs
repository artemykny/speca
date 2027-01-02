use super::{click, open, reset};
use crate::setup::Fixture;
use app::{
    WorkspaceScreen,
    models::{
        fields::{Kind, first_problem, values},
        inspector::Group::Content,
    },
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};

fn setup(
    cx: &mut TestAppContext,
    fixture: Fixture,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, fixture);
    cx.simulate_resize(size(px(1200.), px(840.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    (screen, cx)
}

fn labels(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn choose_type(cx: &mut VisualTestContext, picker: &'static str, option: &'static str) {
    click(cx, picker);
    frame(cx);
    click(cx, option);
    assert!(cx.debug_bounds("type-search").is_none());
}

#[gpui::test]
fn edit_feature_and_resolve_a_new_optional_field(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-add-Content fields");
    frame(cx);
    cx.simulate_input("Reviewer");
    click(cx, "toggle-Optional");
    assert!(labels(cx).contains("Affects 5 entities"));
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(
            model
                .catalog()
                .schema("Feature")
                .fields
                .iter()
                .any(|f| f.name == "Reviewer" && f.optional)
        );
        assert!(first_problem(&values("Checkout", model), model.catalog()).is_some());
    });
    click(cx, "tab-Checkout");
    click(cx, "mark-empty-Reviewer");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(first_problem(&values("Checkout", model), model.catalog()).is_none());
        assert!(first_problem(&values("Cart", model), model.catalog()).is_some());
    });
    screen.update(cx, |g, cx| reset(g, Fixture::EntityTypes, cx));
    cx.run_until_parked();
    screen.read_with(cx, |g, _| {
        assert!(
            !g.sidebar
                .catalog
                .schema("Feature")
                .fields
                .iter()
                .any(|f| f.name == "Reviewer")
        )
    });
}

#[gpui::test]
fn option_removal_is_cancelable_and_keeps_stored_values(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    for confirm in [false, true] {
        click(cx, "type-member-Audience");
        frame(cx);
        click(cx, "remove-option-2");
        click(cx, "dialog-confirm");
        frame(cx);
        assert!(labels(cx).contains("Affects 1 entity"));
        if confirm {
            click(cx, "dialog-confirm");
        } else {
            cx.simulate_keystrokes("escape");
        }
        screen.read_with(cx, |g, cx| {
            let model = g.session().inspector.read(cx);
            let fields = values("Orders", model);
            let (_, value) = fields.iter().find(|(f, _)| f.name == "Audience").unwrap();
            assert_eq!(value.as_ref().unwrap(), "Account holders");
            assert_eq!(first_problem(&fields, model.catalog()).is_some(), confirm);
            assert!(first_problem(&values("Checkout", model), model.catalog()).is_none());
        });
    }
}

#[gpui::test]
fn create_a_package_and_add_a_typed_child(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::TypePackages);
    click(cx, "create-package");
    frame(cx);
    cx.simulate_input("Delivery");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("Plan");
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds("tree-item-type-package-Delivery").is_some());
    click(cx, "type-add-Children");
    frame(cx);
    cx.simulate_input("Backlog");
    click(cx, "reference-type");
    frame(cx);
    assert!(cx.debug_bounds("tree-item-type-choice-String").is_none());
    cx.simulate_input("Feat");
    click(cx, "tree-item-entity-choice-Feature");
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let schema = g.sidebar.catalog.schema("Plan");
        assert_eq!(schema.children.len(), 1);
        assert_eq!(schema.children[0].kind, Some("Feature"));
    });
}

#[gpui::test]
fn update_can_be_inspected_then_applied_across_the_checkout_project(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::TypePackages);
    click(cx, "update-Writing");
    assert!(labels(cx).contains("Affects 4 entities"));
    assert!(
        cx.debug_bounds("Affected entities-Product/Checkout/Guest checkout")
            .is_none()
    );
    click(cx, "tab-Checkout");
    click(cx, "tab-Entity types");
    click(cx, "apply-update");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        let catalog = model.catalog();
        assert_eq!(catalog.kind("Milestone"), "Entity type");
        assert_eq!(
            catalog.schema("Milestone").fields[1].kind,
            Kind::Entity("Date range")
        );
        assert_eq!(catalog.kind("Date"), "Entity type");
        assert!(model.value("Guest checkout", Content, "Body").is_none());
        assert!(
            model
                .value("Guest checkout", Content, "Details")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("email")
        );
        assert!(
            first_problem(&values("Guest checkout", model), catalog)
                .unwrap()
                .contains("Reviewer")
        );
    });
    assert!(labels(cx).contains("4 entities affected."));
    assert!(
        cx.debug_bounds("Affected entities-Product/Checkout/Guest checkout")
            .is_none()
    );
    click(cx, "tree-item-Product/");
    click(cx, "tree-item-Product/Checkout/Guest checkout");
    click(cx, "mark-empty-Reviewer");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(first_problem(&values("Guest checkout", model), model.catalog()).is_none());
        assert!(first_problem(&values("Delivery options", model), model.catalog()).is_some());
    });
}

#[gpui::test]
fn blocked_update_never_installs_dependencies(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::BlockedUpdate);
    click(cx, "apply-update");
    click(cx, "cancel-update");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(model.catalog().path("Specification").is_some());
        assert!(model.catalog().path("Date").is_none());
        assert!(model.catalog().path("Milestone").is_none());
        assert!(model.value("Guest checkout", Content, "Body").is_some());
    });
}

#[gpui::test]
fn marketplace_and_git_sources_install_the_same_transitive_dependencies(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::TypePackages);
    for git in [false, true] {
        screen.update(cx, |g, cx| reset(g, Fixture::TypePackages, cx));
        cx.run_until_parked();
        click(cx, "install-package");
        frame(cx);
        click(
            cx,
            if git {
                "package-source"
            } else {
                "marketplace-package"
            },
        );
        click(cx, "picker-option-1");
        click(cx, "dialog-confirm");
        click(cx, "apply-update");
        for group in [
            "tree-item-type-package-Roadmap",
            "tree-item-type-package-Calendar",
            "tree-item-type-package-Dates",
        ] {
            assert!(cx.debug_bounds(group).is_some(), "{group}");
        }
        screen.read_with(cx, |g, _| {
            for ty in ["Release", "Date range", "Date"] {
                assert!(g.sidebar.catalog.path(ty).is_some());
            }
        });
    }
}

#[gpui::test]
fn a_new_field_can_contain_an_array_of_maps(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-add-Brief fields");
    frame(cx);
    cx.simulate_input("Metrics");
    choose_type(cx, "field-type-0", "tree-item-type-choice-Array");
    assert!(labels(cx).contains("Array items, String"));
    choose_type(cx, "field-type-1", "tree-item-type-choice-Map");
    assert!(labels(cx).contains("Map values, String"));
    let field = cx.debug_bounds("field-type-label-0").unwrap();
    let item = cx.debug_bounds("field-type-label-1").unwrap();
    let value = cx.debug_bounds("field-type-label-2").unwrap();
    assert!(field.left() < item.left() && item.left() < value.left());
    assert_eq!(field.right(), value.right());
    choose_type(cx, "field-type-2", "tree-item-type-choice-Number");
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let field = g
            .sidebar
            .catalog
            .schema("Feature")
            .fields
            .iter()
            .find(|f| f.name == "Metrics")
            .unwrap();
        assert_eq!(field.kind, Kind::Array(&Kind::Map(&Kind::Number)));
    });
}

#[gpui::test]
fn keeping_field_references_only_invalidates_their_owners(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-member-Labels");
    frame(cx);
    click(cx, "remove-member");
    frame(cx);
    click(cx, "keep-field-links");
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert!(model.value("Checkout", Content, "Labels").is_none());
        assert!(
            model
                .details("Payment form", true)
                .depends_on
                .iter()
                .any(|(doc, _)| doc.name == "Checkout")
        );
    });
}

#[gpui::test]
fn the_files_tree_opens_packages_and_new_types_can_be_removed(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "tree-item-Entity types/");
    click(cx, "new-type-Product");
    frame(cx);
    cx.simulate_input("Proposal");
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        assert_eq!(g.sidebar.catalog.kind("Proposal"), "Entity type")
    });
    click(cx, "search-by-type");
    frame(cx);
    assert!(labels(cx).contains("Filter by type, Proposal"));
    assert!(cx.debug_bounds("no-matching-entities").is_some());
    cx.simulate_keystrokes("escape");
    click(cx, "remove-type");
    frame(cx);
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        assert!(g.sidebar.catalog.path("Proposal").is_none());
        assert_eq!(g.sidebar.catalog.kind("Feature"), "Entity type");
    });
}

#[gpui::test]
fn named_plugin_child_uses_the_schema_until_it_has_source(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::TypePackages);
    click(cx, "new-type-Product");
    frame(cx);
    cx.simulate_input("Project");
    click(cx, "dialog-confirm");
    click(cx, "type-add-Children");
    frame(cx);
    cx.simulate_input("Client");
    click(cx, "toggle-Named child");
    click(cx, "reference-type");
    frame(cx);
    cx.simulate_input("Go module");
    assert!(
        cx.debug_bounds("tree-selection-entity-choice-Go module")
            .is_some()
    );
    cx.simulate_keystrokes("down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(labels(cx).contains("Entity type, Go module"));
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let child = g.sidebar.catalog.schema("Project").children[0];
        assert!(child.named);
        assert_eq!(child.kind, Some("Go module"));
    });
    screen.update(cx, |g, cx| {
        app::views::window_layout::open_file(g, "Product/", cx)
    });
    cx.run_until_parked();
    click(cx, "add-child-Items");
    click(cx, "menu-0-row-1");
    frame(cx);
    cx.simulate_input("Store");
    cx.simulate_keystrokes("enter");
    let store = screen.read_with(cx, |g, _| {
        g.sidebar
            .catalog
            .members("Product/", "Items")
            .last()
            .unwrap()
    });
    screen.update(cx, |g, cx| {
        app::views::window_layout::open_file(g, store, cx)
    });
    cx.run_until_parked();
    click(cx, "add-child-Client");
    frame(cx);
    cx.simulate_keystrokes("enter");
    let client = screen.read_with(cx, |g, _| {
        let catalog = &g.sidebar.catalog;
        let client = catalog.members(store, "Client").next().unwrap();
        assert_eq!(catalog.kind(catalog.key(client)), "Go module");
        client
    });
    screen.update(cx, |g, cx| {
        app::views::window_layout::open_file(g, client, cx)
    });
    cx.run_until_parked();
    click(cx, "editor-Module path");
    cx.simulate_input("example.com/checkout");
    screen.read_with(cx, |g, cx| {
        let model = g.session().inspector.read(cx);
        assert_eq!(
            model.value(client, Content, "Module path").unwrap(),
            "example.com/checkout"
        );
    });
}

#[gpui::test]
fn sidebar_groups_definitions_and_sdk_types_are_read_only(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    assert!(labels(cx).contains("5 entities"));
    assert!(cx.debug_bounds("type-instances").is_none());
    assert!(cx.debug_bounds("type-packages").is_none());
    click(cx, "tree-item-type-package-Product");
    assert!(cx.debug_bounds("tree-item-Entity types/Feature").is_none());
    assert!(
        cx.debug_bounds("tree-selection-type-package-Product")
            .is_some()
    );
    assert!(cx.debug_bounds("tree-item-Entity types/Screen").is_some());
    click(cx, "tree-item-type-package-Design");
    assert!(cx.debug_bounds("tree-item-Entity types/Screen").is_none());
    assert!(
        cx.debug_bounds("tree-item-Entity types/Specification")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tree-item-Entity types/Go code/Go module")
            .is_none()
    );
    click(cx, "tree-item-type-package-Go code");
    click(cx, "tree-item-Entity types/Go code/Go module");
    assert!(cx.debug_bounds("sdk-definition").is_some());
    assert!(cx.debug_bounds("toggle-Content fields").is_none());
    assert!(cx.debug_bounds("remove-type").is_none());
    screen.read_with(cx, |g, cx| {
        assert!(!g.can_edit("Go module", cx));
        assert!(g.can_edit(crate::project::go::MODULE, cx));
    });
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("create-package").is_some());
}

#[gpui::test]
fn change_structure_without_losing_the_selected_value_type(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "toggle-Content fields");
    assert!(cx.debug_bounds("type-member-Labels").is_none());
    click(cx, "toggle-Content fields");
    click(cx, "type-add-Content fields");
    frame(cx);
    cx.simulate_input("Reviewer");
    click(cx, "field-type-0");
    frame(cx);
    cx.simulate_input("Specification");
    cx.simulate_keystrokes("enter");
    choose_type(cx, "field-type-0", "tree-item-type-choice-Array");
    assert!(labels(cx).contains("Array items, Specification"));
    choose_type(cx, "field-type-0", "tree-item-type-choice-Map");
    assert!(labels(cx).contains("Map values, Specification"));
    click(cx, "field-type-0");
    frame(cx);
    cx.simulate_input("Writing");
    click(cx, "tree-item-entity-choice-Specification");
    assert!(cx.debug_bounds("field-type-1").is_none());
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let field = g.sidebar.catalog.schema("Feature").fields.last().unwrap();
        assert_eq!(field.name, "Reviewer");
        assert_eq!(field.kind, Kind::Entity("Specification"));
    });
}

#[gpui::test]
fn filtering_keeps_the_type_search_in_place_on_both_sides_of_the_row(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-member-Labels");
    frame(cx);
    choose_type(cx, "field-type-1", "tree-item-type-choice-Array");
    for (width, height) in [(1160., 780.), (820., 600.)] {
        cx.simulate_resize(size(px(width), px(height)));
        frame(cx);
        click(cx, "field-type-2");
        frame(cx);
        let search = cx.debug_bounds("type-search").unwrap();
        let results = cx.debug_bounds("type-results").unwrap();
        let trigger = cx.debug_bounds("field-type-2").unwrap();
        assert!(search.top() >= px(0.) && results.bottom() <= px(height));
        assert!(search.top() > trigger.bottom() || results.bottom() < trigger.top());
        assert!(
            results.contains(
                &cx.debug_bounds("tree-item-type-choice-Map")
                    .unwrap()
                    .center()
            )
        );
        cx.simulate_input("Go source");
        assert_eq!(
            cx.debug_bounds("type-search").unwrap().origin,
            search.origin
        );
        assert!(
            cx.debug_bounds("tree-item-entity-choice-Go source file")
                .is_some()
        );
        cx.simulate_keystrokes("escape");
    }
}

#[gpui::test]
fn nested_types_support_package_browsing_and_search(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-add-Content fields");
    frame(cx);
    cx.simulate_input("Views");
    choose_type(cx, "field-type-0", "tree-item-type-choice-Map");
    choose_type(cx, "field-type-1", "tree-item-type-choice-Array");
    click(cx, "field-type-2");
    frame(cx);
    assert!(cx.debug_bounds("tree-item-entity-choice-Feature").is_some());
    click(cx, "tree-item-type-choice-package-Product");
    assert!(cx.debug_bounds("tree-item-entity-choice-Feature").is_none());
    assert!(cx.debug_bounds("tree-item-Entity types/Feature").is_some());
    click(cx, "type-search");
    cx.simulate_input("missing type");
    assert!(cx.debug_bounds("tree-item-type-choice-Map").is_none());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("type-search").is_none());
    assert!(labels(cx).contains("Array items, String"));
    click(cx, "field-type-2");
    frame(cx);
    assert!(cx.debug_bounds("tree-item-type-choice-Map").is_some());
    cx.simulate_input("Design");
    assert!(cx.debug_bounds("tree-item-entity-choice-Feature").is_none());
    click(cx, "tree-item-entity-choice-Screen");
    assert!(labels(cx).contains("Array items, Screen"));
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let field = g.sidebar.catalog.schema("Feature").fields.last().unwrap();
        assert_eq!(field.kind, Kind::Map(&Kind::Array(&Kind::Entity("Screen"))));
    });
}

#[gpui::test]
fn map_values_can_be_arrays_of_selections(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-add-Content fields");
    frame(cx);
    cx.simulate_input("Availability");
    choose_type(cx, "field-type-0", "tree-item-type-choice-Map");
    choose_type(cx, "field-type-1", "tree-item-type-choice-Array");
    choose_type(cx, "field-type-2", "tree-item-type-choice-Selection");
    click(cx, "type-option-0");
    cx.simulate_input("Available");
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let field = g.sidebar.catalog.schema("Feature").fields.last().unwrap();
        assert_eq!(
            field.kind,
            Kind::Map(&Kind::Array(&Kind::Choice(&["Available"])))
        );
    });
}

#[gpui::test]
fn replacing_a_map_value_with_boolean_removes_deeper_settings(cx: &mut TestAppContext) {
    let (screen, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "type-member-Labels");
    frame(cx);
    choose_type(cx, "field-type-1", "tree-item-type-choice-Array");
    choose_type(cx, "field-type-2", "tree-item-type-choice-Selection");
    assert!(cx.debug_bounds("type-option-0").is_some());
    choose_type(cx, "field-type-1", "tree-item-type-choice-Boolean");
    assert!(cx.debug_bounds("field-type-2").is_none());
    assert!(cx.debug_bounds("type-option-0").is_none());
    click(cx, "dialog-confirm");
    frame(cx);
    click(cx, "dialog-confirm");
    screen.read_with(cx, |g, _| {
        let field = g
            .sidebar
            .catalog
            .schema("Feature")
            .fields
            .iter()
            .find(|f| f.name == "Labels")
            .unwrap();
        assert_eq!(field.kind, Kind::Map(&Kind::Boolean));
    });
}

#[gpui::test]
fn the_inspector_searches_only_instances_of_the_open_type(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx, Fixture::EntityTypes);
    click(cx, "tree-item-Entity types/Specification");
    assert!(cx.debug_bounds("relation-Guest checkout").is_none());
    click(cx, "group-Used by");
    assert!(cx.debug_bounds("search-by-type").is_none());
    click(cx, "group-Used by");
    assert!(labels(cx).contains("All entities of type Specification"));
    click(cx, "search-by-type");
    frame(cx);
    assert!(labels(cx).contains("Filter by type, Specification"));
    let guest = "search-result-Product/Checkout/Guest checkout";
    let delivery = "search-result-Product/Checkout/Delivery options";
    assert!(cx.debug_bounds(guest).is_some());
    assert!(cx.debug_bounds(delivery).is_some());
    assert!(
        cx.debug_bounds("search-result-Entity types/Specification")
            .is_none()
    );
    assert!(cx.debug_bounds("search-result-Product/Checkout").is_none());
    cx.simulate_input("delivery");
    assert!(cx.debug_bounds(guest).is_none());
    click(cx, delivery);
    assert!(
        cx.debug_bounds("entity-Product/Checkout/Delivery options")
            .is_some()
    );
    assert!(cx.debug_bounds("group-Used by").is_some());
    assert!(cx.debug_bounds("search-by-type").is_none());
}
