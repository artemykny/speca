use super::*;
use crate::{catalog::StoryState, stories::left_sidebar::click, tests::focus_story};
use gpui::{Modifiers, TestAppContext, VisualTestContext, point, size};
use serde_json::json;

fn start_edit(cx: &mut VisualTestContext, selector: &'static str) {
    click(cx, selector);
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("entity-editor").is_some());
}

fn save(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert!(cx.debug_bounds("entity-editor").is_none());
}

fn click_confirm(cx: &mut VisualTestContext) {
    let dialog = cx.debug_bounds("dialog-panel").unwrap();
    cx.simulate_click(
        point(dialog.right() - px(64.), dialog.bottom() - px(42.)),
        Modifiers::none(),
    );
}

#[track_caller]
fn confirm(cx: &mut VisualTestContext) {
    click_confirm(cx);
    assert!(cx.debug_bounds("dialog-panel").is_none());
}

fn check(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(
        point(bounds.left() + px(8.), bounds.center().y),
        Modifiers::none(),
    );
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
fn brief_expansion_and_edits_belong_to_the_entity_until_reset(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(1500.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("field-Body").is_some());
    assert!(cx.debug_bounds("field-Intent").is_none());
    assert!(cx.debug_bounds("edit-Feature").is_none());
    click(cx, "entity-parent");
    click(cx, "table-row-Design/Receipt");
    click(cx, "toggle-brief");
    assert!(cx.debug_bounds("field-Body").is_some());
    start_edit(cx, "edit-Intent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Discard this change.");
    cx.simulate_keystrokes("escape");
    gallery.update(cx, |g, cx| {
        assert!(
            g.story
                .state::<Inspector>(cx)
                .read(cx)
                .saved("Receipt", Group::Brief, "Intent")
                .is_none()
        );
    });
    start_edit(cx, "edit-Intent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Show an itemized receipt.");
    save(cx);
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("field-Intent").is_none());
    click(cx, "table-row-Design/Receipt");
    assert!(cx.debug_bounds("field-Intent").is_some());
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story
                .state::<Inspector>(cx)
                .read(cx)
                .saved("Receipt", Group::Brief, "Intent"),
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
fn repair_unset_and_retired_fields_and_save_typed_values(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1400.), px(1020.)));
    cx.run_until_parked();
    click(cx, "tree-item-Design/Cart drawer");
    assert!(cx.debug_bounds("status-Invalid").is_some());
    start_edit(cx, "edit-Primary action");
    check(cx, "mark-empty");
    assert!(cx.debug_bounds("editor-text").is_some());
    confirm(cx);
    assert!(cx.debug_bounds("status-Invalid").is_some());
    start_edit(cx, "edit-Status");
    assert!(cx.debug_bounds("field-error").is_some());
    click(cx, "editor-choice");
    click(cx, "picker-option-2");
    confirm(cx);
    assert!(cx.debug_bounds("status-Fresh").is_some());

    start_edit(cx, "edit-Step");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("bad");
    assert!(cx.debug_bounds("field-error").is_some());
    click_confirm(cx);
    assert!(cx.debug_bounds("entity-editor").is_some());
    click(cx, "editor-text");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("3.5");
    confirm(cx);
    start_edit(cx, "edit-Requires sign-in");
    check(cx, "editor-boolean");
    confirm(cx);
    click(cx, "toggle-brief");
    start_edit(cx, "edit-Feature");
    click(cx, "editor-choice");
    click(cx, "picker-option-1");
    confirm(cx);
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "toggle-brief");
    assert!(cx.debug_bounds("edit-Feature").is_none());
    assert!(cx.debug_bounds("field-Status").is_some());
    gallery.update(cx, |g, cx| {
        let state = g.story.state::<Inspector>(cx);
        let model = state.read(cx);
        let content = |field| model.saved("Cart drawer", Group::Content, field);
        assert_eq!(content("Primary action"), Some(&Value::Null));
        assert_eq!(content("Status"), Some(&json!("Approved")));
        assert_eq!(content("Step"), Some(&json!(3.5)));
        assert_eq!(content("Requires sign-in"), Some(&json!(true)));
        assert_eq!(
            model.saved("Cart drawer", Group::Brief, "Feature"),
            Some(&json!("Checkout"))
        );
    });
}

#[gpui::test]
fn marking_a_field_empty_disables_the_input_and_keeps_its_draft(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, STORY.name);
    cx.simulate_resize(size(px(960.), px(900.)));
    cx.run_until_parked();
    start_edit(cx, "edit-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Confirm payment");
    let initial = cx.debug_bounds("dialog-panel").unwrap();
    check(cx, "mark-empty");
    assert_eq!(cx.debug_bounds("dialog-panel"), Some(initial));
    click(cx, "editor-text");
    cx.simulate_keystrokes("backspace");
    check(cx, "mark-empty");
    confirm(cx);
    gallery.update(cx, |g, cx| {
        assert_eq!(
            g.story.state::<Inspector>(cx).read(cx).saved(
                "Payment form",
                Group::Content,
                "Primary action"
            ),
            Some(&json!("Confirm payment"))
        );
    });
}

#[gpui::test]
fn edit_collections_and_visit_each_child_of_a_feature(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1400.), px(1260.)));
    cx.run_until_parked();
    click(cx, "tree-item-Product/Checkout");
    start_edit(cx, "edit-Acceptance criteria");
    click(cx, "editor-add");
    click(cx, "editor-item-2");
    cx.simulate_input("Remember the delivery method.");
    confirm(cx);
    start_edit(cx, "edit-Labels");
    click(cx, "editor-add");
    click(cx, "editor-key-2");
    cx.simulate_input("guest");
    assert!(cx.debug_bounds("field-error").is_some());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("delivery");
    click(cx, "editor-item-2");
    cx.simulate_input("Delivery");
    confirm(cx);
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
        let content = |field| model.saved("Checkout", Group::Content, field).unwrap();
        assert_eq!(
            content("Acceptance criteria")[2],
            "Remember the delivery method."
        );
        assert_eq!(content("Labels")["delivery"], "Delivery");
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
    assert!(cx.debug_bounds("edit-Intent").is_none());
    assert!(cx.debug_bounds("edit-Body").is_none());
    click(cx, "table-row-Product/Checkout/Delivery options");
    assert!(cx.debug_bounds("field-Body").is_some());
    click(cx, "toggle-brief");
    start_edit(cx, "edit-Intent");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Show delivery dates before payment.");
    save(cx);
    click(cx, "entity-parent");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("status-Fresh").is_some());
    gallery.update(cx, |g, cx| {
        let state = g.story.state::<Inspector>(cx);
        let model = state.read(cx);
        assert_eq!(
            model.saved("Delivery options", Group::Brief, "Intent"),
            Some(&json!("Show delivery dates before payment."))
        );
        for name in ["Checkout", "Guest checkout", "Payment rules"] {
            assert_eq!(model.saved(name, Group::Brief, "Intent"), None);
        }
    });
}

#[gpui::test]
fn workspace_updates_the_inspector_when_navigating_after_edits(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, "Workspace screen");
    cx.simulate_resize(size(px(1380.), px(1400.)));
    cx.run_until_parked();
    click(cx, "tree-item-Product/Cart");
    start_edit(cx, "edit-Summary");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Update the total immediately.");
    save(cx);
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
