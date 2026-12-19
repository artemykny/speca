use super::*;
use crate::{catalog::StoryState, stories::left_sidebar::click, tests::focus_story};
use gpui::{TestAppContext, VisualTestContext, size};
use serde_json::json;

fn replace(cx: &mut VisualTestContext, selector: &'static str, text: &str) {
    click(cx, selector);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input(text);
}

#[test]
fn each_workspace_entry_has_a_view_and_a_unique_name() {
    let mut names = std::collections::HashSet::new();
    for &path in ENTRIES {
        let name = file_name(path);
        assert!(names.insert(name), "Duplicate entity name {name}");
        if let Some(parent) = parent(path) {
            assert!(ENTRIES.contains(&parent), "Missing parent for {path}");
            let fields = sample::child_fields(Inspector::kind(file_name(parent)));
            let mut matching = fields
                .iter()
                .filter(|field| children::members(parent, field.name).any(|p| p == path));
            let field = matching.next().expect("Every child belongs to a field");
            assert!(matching.next().is_none(), "{path} appears in two fields");
            assert!(field.kind.is_none_or(|kind| Inspector::kind(name) == kind));
        }
        let fields = sample::fields(name, &Inspector::default());
        if Inspector::kind(name) == "Entity type" {
            assert!(!sample::schema(name).is_empty());
        } else {
            assert!(!fields.is_empty());
            assert_eq!(
                first_problem(&fields).is_some(),
                name == "Cart drawer",
                "{name}"
            );
        }
    }
}

#[gpui::test]
fn each_brief_field_has_an_aligned_column(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, STORY.name);
    for width in [1040., 400.] {
        cx.simulate_resize(size(px(width), px(1200.)));
        cx.run_until_parked();
        let components = cx.debug_bounds("child-table-Components").unwrap();
        let rules = cx.debug_bounds("child-table-Design rules").unwrap();
        assert!(components.bottom() < rules.top());
        assert!(cx.debug_bounds("child-table-Specification").is_none());
        let card = cx
            .debug_bounds("table-row-Design/Payment form/Card selector")
            .unwrap();
        let billing = cx
            .debug_bounds("table-row-Design/Payment form/Billing address")
            .unwrap();
        let errors = cx
            .debug_bounds("table-row-Design/Payment form/Inline errors")
            .unwrap();
        let payment = cx
            .debug_bounds("table-row-Design/Payment form/Payment progress")
            .unwrap();
        assert!(components.top() < card.top() && card.bottom() <= billing.top());
        assert!(billing.bottom() <= components.bottom());
        assert!(rules.top() < errors.top() && errors.bottom() <= payment.top());
        assert!(payment.bottom() <= rules.bottom());
        let name = cx
            .debug_bounds("table-cell-Design/Payment form/Card selector-Name")
            .unwrap();
        let intent = cx
            .debug_bounds("table-cell-Design/Payment form/Card selector-Intent")
            .unwrap();
        let feature = cx
            .debug_bounds("table-cell-Design/Payment form/Card selector-Feature")
            .unwrap();
        let priority = cx
            .debug_bounds("table-cell-Design/Payment form/Inline errors-Priority")
            .unwrap();
        assert_eq!(name.right(), feature.left());
        assert_eq!(feature.right(), intent.left());
        assert_eq!(feature.left(), priority.left());
        assert_eq!(
            feature.left(),
            cx.debug_bounds("table-header-Components-Feature")
                .unwrap()
                .left()
        );
        assert!(intent.right() <= components.right());
        if width > 900. {
            assert_eq!(components.size.width, px(840.));
        }
        assert!(
            cx.debug_bounds("table-cell-Design/Payment form/Card selector-Body")
                .is_none()
        );
    }
    click(cx, "table-cell-Design/Payment form/Inline errors-Priority");
    assert!(
        cx.debug_bounds("entity-Design/Payment form/Inline errors")
            .is_some()
    );
    assert!(cx.debug_bounds("child-table-Design rules").is_none());
    click(cx, "entity-parent");
    click(cx, "table-cell-Design/Payment form/Card selector-Name");
    assert!(
        cx.debug_bounds("entity-Design/Payment form/Card selector")
            .is_some()
    );
}

#[gpui::test]
fn outline_sections_collapse_independently_and_keep_state_on_return(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1400.), px(1080.)));
    cx.run_until_parked();
    let components = "child-table-Components";
    let rules = "child-table-Design rules";
    click(cx, "toggle-table-Components");
    assert!(cx.debug_bounds(components).is_none());
    assert!(cx.debug_bounds(rules).is_some());
    click(cx, "table-row-Design/Payment form/Inline errors");
    click(cx, "entity-parent");
    assert!(cx.debug_bounds(components).is_none());
    click(cx, "toggle-table-Components");
    assert!(cx.debug_bounds(components).is_some());
    click(cx, "table-row-Design/Payment form/Order total");
    assert!(
        cx.debug_bounds("entity-Design/Payment form/Order total")
            .is_some()
    );
}

#[gpui::test]
fn keyboard_opens_a_child_from_the_table(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, STORY.name);
    click(cx, "entity-parent");
    click(cx, "toggle-brief");
    click(cx, "toggle-brief");
    // Parent link, section disclosure, then the first child.
    cx.simulate_keystrokes("tab tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("entity-Design/Cart drawer").is_some());
}

#[gpui::test]
fn parent_and_child_navigation_show_only_direct_children(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(1500.)));
    cx.run_until_parked();
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Design/").is_some());
    assert!(cx.debug_bounds("field-Body").is_none());
    assert!(
        cx.debug_bounds("table-cell-Design/Receipt-Intent")
            .is_some()
    );
    assert!(
        cx.debug_bounds("table-cell-Design/Receipt-Feature")
            .is_some()
    );
    assert!(cx.debug_bounds("table-cell-Design/Receipt-Body").is_none());
    assert!(
        cx.debug_bounds("table-cell-Design/Receipt-Status")
            .is_none()
    );
    assert!(cx.debug_bounds("table-row-Design/Receipt").is_some());
    assert!(cx.debug_bounds("table-row-Product/Checkout").is_none());
    click(cx, "entity-parent");
    click(cx, "table-row-Product/");
    assert!(
        cx.debug_bounds("table-row-Product/Emails/Order emails")
            .is_none()
    );
    click(cx, "table-row-Product/Emails/");
    click(cx, "table-row-Product/Emails/Order emails");
    assert!(
        cx.debug_bounds("entity-Product/Emails/Order emails")
            .is_some()
    );
    assert!(cx.debug_bounds("field-Summary").is_some());
}

#[gpui::test]
fn brief_and_parent_share_the_first_row_above_content(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(400.), px(516.)));
    cx.run_until_parked();
    let toggle = cx.debug_bounds("toggle-brief").unwrap();
    let parent = cx.debug_bounds("entity-parent").unwrap();
    let content = cx.debug_bounds("field-Body").unwrap();
    assert_eq!(toggle.top(), parent.top());
    assert!(toggle.right() <= parent.left());
    assert!(toggle.bottom() <= content.top());
    click(cx, "toggle-brief");
    assert_eq!(cx.debug_bounds("toggle-brief"), Some(toggle));
    let first = cx.debug_bounds("field-Intent").unwrap();
    let last = cx.debug_bounds("field-Feature").unwrap();
    assert!(first.top() >= toggle.bottom());
    assert!(last.bottom() <= cx.debug_bounds("field-Body").unwrap().top());
    click(cx, "toggle-brief");
    assert_eq!(cx.debug_bounds("field-Body"), Some(content));
}

#[gpui::test]
fn editing_body_keeps_fields_and_tables_in_place(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    let root = gallery.read_with(cx, |g, _| g.focus.clone());
    let bounds = |cx: &mut VisualTestContext| {
        [
            "field-Body",
            "field-Primary action",
            "field-Status",
            "field-Step",
            "field-Requires sign-in",
            "child-table-Components",
            "child-table-Design rules",
        ]
        .map(|selector| cx.debug_bounds(selector).expect(selector))
    };
    for (width, punctuation) in [(1040., "!"), (400., ".")] {
        cx.simulate_resize(size(px(width), px(1200.)));
        cx.run_until_parked();
        let initial = bounds(cx);
        click(cx, "field-Body");
        assert_eq!(bounds(cx), initial);
        for selector in [
            "dialog-panel",
            "edit-Body",
            "edit-Step",
            "editor-save",
            "editor-cancel",
        ] {
            assert!(cx.debug_bounds(selector).is_none(), "{selector}");
        }
        // Change just the last character to avoid reflowing the text.
        cx.simulate_keystrokes("ctrl-end shift-left");
        cx.simulate_input(punctuation);
        assert_eq!(bounds(cx), initial);
        click(cx, "editor-Step");
        assert_eq!(bounds(cx), initial);
        cx.simulate_keystrokes("escape");
        assert_eq!(bounds(cx), initial);
        assert!(cx.update(|window, _| root.is_focused(window)));
        click(cx, "editor-Primary action");
        assert_eq!(bounds(cx), initial);
        cx.simulate_click(gpui::point(px(12.), px(12.)), gpui::Modifiers::none());
        assert_eq!(bounds(cx), initial);
        assert!(cx.update(|window, _| root.is_focused(window)));
    }
}

#[gpui::test]
fn boolean_field_toggles_once_by_box_label_or_keyboard(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    let state = gallery.update(cx, |g, cx| g.story.state::<Inspector>(cx));
    let field = "field-Requires sign-in";
    let checkbox = "editor-Requires sign-in";
    let row = cx.debug_bounds(field).unwrap();
    let indicator = cx.debug_bounds(checkbox).unwrap();
    assert_eq!(indicator.size, size(px(16.), px(16.)));
    assert_eq!(
        indicator.left(),
        cx.debug_bounds("editor-Step").unwrap().left()
    );
    let assert_checked = |cx: &mut VisualTestContext, checked: bool| {
        state.read_with(cx, |model, _| {
            let (_, value) = sample::fields("Payment form", model)
                .into_iter()
                .find(|(field, _)| field.name == "Requires sign-in")
                .unwrap();
            assert_eq!(value, Some(Value::Bool(checked)));
        });
        assert_eq!(cx.debug_bounds(field), Some(row));
        assert_eq!(cx.debug_bounds(checkbox), Some(indicator));
    };
    click(cx, checkbox);
    assert_checked(cx, false);
    cx.simulate_click(
        gpui::point(row.left() + px(25.), row.center().y),
        gpui::Modifiers::none(),
    );
    assert_checked(cx, true);
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").unwrap(),
    });
    assert_checked(cx, false);
}

#[gpui::test]
fn markdown_changes_take_effect_as_the_user_types(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    let state = gallery.update(cx, |g, cx| g.story.state::<Inspector>(cx));
    replace(cx, "field-Body", "Review the **total**.");
    state.read_with(cx, |model, _| {
        assert_eq!(
            model.changed("Payment form", Group::Content, "Body"),
            Some(&json!("Review the **total**."))
        );
    });
    cx.simulate_keystrokes("enter");
    cx.simulate_input("- Confirm payment.");
    state.read_with(cx, |model, _| {
        assert_eq!(
            model.changed("Payment form", Group::Content, "Body"),
            Some(&json!("Review the **total**.\n- Confirm payment."))
        );
    });
}

#[gpui::test]
fn body_changes_survive_tab_switches_and_stay_with_each_entity(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1400.), px(900.)));
    cx.run_until_parked();
    let state = gallery.update(cx, |g, cx| g.story.state::<Inspector>(cx));
    replace(cx, "field-Body", "Confirm the amount.");
    state.read_with(cx, |model, _| {
        assert_eq!(
            model.changed("Payment form", Group::Content, "Body"),
            Some(&json!("Confirm the amount."))
        );
        assert_eq!(model.changed("Receipt", Group::Content, "Body"), None);
    });
    click(cx, "tab-Receipt");
    replace(cx, "field-Body", "Show the receipt.");
    click(cx, "tab-Payment form");
    click(cx, "field-Body");
    cx.simulate_keystrokes("ctrl-end");
    cx.simulate_input(" Then pay.");
    state.read_with(cx, |model, _| {
        assert_eq!(
            model.changed("Payment form", Group::Content, "Body"),
            Some(&json!("Confirm the amount. Then pay."))
        );
        assert_eq!(
            model.changed("Receipt", Group::Content, "Body"),
            Some(&json!("Show the receipt."))
        );
    });
}

#[gpui::test]
fn brief_expansion_and_edits_belong_to_the_entity_until_reset(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(1500.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("field-Body").is_some());
    assert!(cx.debug_bounds("field-Intent").is_none());
    assert!(cx.debug_bounds("editor-Feature").is_none());
    click(cx, "entity-parent");
    click(cx, "table-row-Design/Receipt");
    click(cx, "toggle-brief");
    assert!(cx.debug_bounds("field-Body").is_some());
    replace(cx, "field-Intent", "Show an itemized receipt.");
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("field-Intent").is_none());
    click(cx, "table-row-Design/Receipt");
    assert!(cx.debug_bounds("field-Intent").is_some());
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story
                .state::<Inspector>(cx)
                .read(cx)
                .changed("Receipt", Group::Brief, "Intent"),
            Some(&Value::from("Show an itemized receipt."))
        );
        g.story = StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "entity-parent");
    click(cx, "table-row-Design/Receipt");
    assert!(cx.debug_bounds("field-Intent").is_none());
}

#[gpui::test]
fn repair_unset_and_retired_fields_and_update_typed_values(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1400.), px(1020.)));
    cx.run_until_parked();
    click(cx, "tree-item-Design/Cart drawer");
    assert!(cx.debug_bounds("status-Invalid").is_some());
    click(cx, "mark-empty-Primary action");
    assert!(cx.debug_bounds("status-Invalid").is_some());
    assert!(cx.debug_bounds("field-error").is_some());
    click(cx, "editor-Status");
    click(cx, "picker-option-2");
    assert!(cx.debug_bounds("status-Fresh").is_some());
    assert!(cx.debug_bounds("field-error").is_none());

    replace(cx, "editor-Step", "2");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("bad");
    assert!(cx.debug_bounds("field-error").is_some());
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story
                .state::<Inspector>(cx)
                .read(cx)
                .changed("Cart drawer", Group::Content, "Step"),
            Some(&json!(2))
        );
    });
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("3.5");
    assert!(cx.debug_bounds("field-error").is_none());
    click(cx, "editor-Requires sign-in");
    click(cx, "toggle-brief");
    click(cx, "editor-Feature");
    click(cx, "picker-option-1");
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "toggle-brief");
    assert!(cx.debug_bounds("editor-Feature").is_none());
    assert!(cx.debug_bounds("field-Status").is_some());
    gallery.update(cx, |g, cx| {
        let state = g.story.state::<Inspector>(cx);
        let model = state.read(cx);
        let content = |field| model.changed("Cart drawer", Group::Content, field);
        assert_eq!(content("Primary action"), Some(&Value::Null));
        assert_eq!(content("Status"), Some(&json!("Approved")));
        assert_eq!(content("Step"), Some(&json!(3.5)));
        assert_eq!(content("Requires sign-in"), Some(&json!(true)));
        assert_eq!(
            model.changed("Cart drawer", Group::Brief, "Feature"),
            Some(&json!("Checkout"))
        );
    });
}

#[gpui::test]
fn empty_fields_can_be_restored_or_edited_directly(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(900.)));
    cx.run_until_parked();
    replace(cx, "editor-Primary action", "Confirm payment");
    let initial = cx.debug_bounds("editor-Primary action").unwrap();
    click(cx, "mark-empty-Primary action");
    assert_eq!(cx.debug_bounds("editor-Primary action"), Some(initial));
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story.state::<Inspector>(cx).read(cx).changed(
                "Payment form",
                Group::Content,
                "Primary action"
            ),
            Some(&Value::Null)
        );
    });
    click(cx, "mark-empty-Primary action");
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story.state::<Inspector>(cx).read(cx).changed(
                "Payment form",
                Group::Content,
                "Primary action"
            ),
            Some(&json!("Confirm payment"))
        );
    });
    click(cx, "mark-empty-Primary action");
    click(cx, "editor-Primary action");
    cx.simulate_input("Pay");
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story.state::<Inspector>(cx).read(cx).changed(
                "Payment form",
                Group::Content,
                "Primary action"
            ),
            Some(&json!("Pay"))
        );
    });
}

#[gpui::test]
fn edit_collections_and_visit_each_child_of_a_feature(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1400.), px(1260.)));
    cx.run_until_parked();
    click(cx, "tree-item-Product/Checkout");
    click(cx, "editor-add-Acceptance criteria");
    click(cx, "editor-item-Acceptance criteria-2");
    cx.simulate_input("Remember the delivery method.");
    click(cx, "editor-add-Labels");
    click(cx, "editor-key-2");
    cx.simulate_input("delivery");
    click(cx, "editor-item-Labels-2");
    cx.simulate_input("Delivery");
    click(cx, "editor-key-2");
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("guest".into()));
    cx.simulate_keystrokes("ctrl-a ctrl-v");
    assert!(cx.debug_bounds("field-error").is_some());
    gallery.update(cx, |g, cx| {
        let state = g.story.state::<Inspector>(cx);
        let labels = state
            .read(cx)
            .changed("Checkout", Group::Content, "Labels")
            .unwrap();
        assert_eq!(labels["guest"], "Continue as guest");
        assert_eq!(labels["delivery"], "Delivery");
    });
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("shipping");
    assert!(cx.debug_bounds("field-error").is_none());
    for (row, page) in [
        (
            "table-row-Product/Checkout/Guest checkout",
            "entity-Product/Checkout/Guest checkout",
        ),
        (
            "table-row-Product/Checkout/Delivery options",
            "entity-Product/Checkout/Delivery options",
        ),
        (
            "table-row-Product/Checkout/Payment rules",
            "entity-Product/Checkout/Payment rules",
        ),
        (
            "table-row-Product/Checkout/Delivery area",
            "entity-Product/Checkout/Delivery area",
        ),
    ] {
        click(cx, row);
        assert!(cx.debug_bounds(page).is_some());
        assert!(cx.debug_bounds("status-Outdated").is_some());
        assert!(cx.debug_bounds("field-Acceptance criteria").is_none());
        click(cx, "entity-parent");
    }
    gallery.update(cx, |g, cx| {
        let state = g.story.state::<Inspector>(cx);
        let model = state.read(cx);
        let content = |field| model.changed("Checkout", Group::Content, field).unwrap();
        assert_eq!(
            content("Acceptance criteria")[2],
            "Remember the delivery method."
        );
        assert_eq!(content("Labels")["shipping"], "Delivery");
        assert_eq!(content("Labels")["guest"], "Continue as guest");
    });
}

#[gpui::test]
fn child_sections_show_only_the_brief_until_opened(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1380.), px(1060.)));
    cx.run_until_parked();
    click(cx, "tree-item-Product/Checkout");
    let summary = cx.debug_bounds("field-Summary").unwrap();
    let child = cx
        .debug_bounds("table-cell-Product/Checkout/Delivery options-Intent")
        .unwrap();
    assert!(summary.bottom() <= child.top());
    assert!(
        cx.debug_bounds("table-cell-Product/Checkout/Delivery options-Body")
            .is_none()
    );
    assert!(cx.debug_bounds("field-Intent").is_none());
    assert!(cx.debug_bounds("field-Body").is_none());
    click(cx, "table-row-Product/Checkout/Delivery options");
    assert!(cx.debug_bounds("field-Body").is_some());
    click(cx, "toggle-brief");
    replace(cx, "field-Intent", "Show delivery dates before payment.");
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("status-Fresh").is_some());
    gallery.update(cx, |g, cx| {
        let state = g.story.state::<Inspector>(cx);
        let model = state.read(cx);
        assert_eq!(
            model.changed("Delivery options", Group::Brief, "Intent"),
            Some(&json!("Show delivery dates before payment."))
        );
        for name in ["Checkout", "Guest checkout", "Payment rules"] {
            assert_eq!(model.changed(name, Group::Brief, "Intent"), None);
        }
    });
}

#[gpui::test]
fn workspace_updates_the_inspector_when_navigating_after_edits(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1380.), px(1400.)));
    cx.run_until_parked();
    click(cx, "tree-item-Product/Cart");
    replace(cx, "field-Summary", "Update the total immediately.");
    assert!(cx.debug_bounds("status-Fresh").is_some());
    click(cx, "tree-item-Product/Checkout");
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    assert!(cx.debug_bounds("status-Fresh").is_some());
    click(cx, "Forward");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("tab-Product").is_some());
    click(cx, "table-row-Product/Orders");
    assert!(cx.debug_bounds("entity-Product/Orders").is_some());
    assert!(cx.debug_bounds("status-Fresh").is_some());
}
