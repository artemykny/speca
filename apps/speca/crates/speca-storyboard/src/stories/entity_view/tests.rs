use crate::tests::{click, focus_story};
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn entity_only_replaces_its_immediate_slots(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::STORY.name);
    cx.simulate_resize(size(px(1040.), px(1100.)));
    cx.run_until_parked();
    let parts = [
        "entity-header",
        "field-group-Brief",
        "field-group-Content",
        "child-table-Components",
    ];
    let bounds = parts.map(|part| cx.debug_bounds(part).expect(part));
    assert!(
        bounds
            .windows(2)
            .all(|pair| pair[0].bottom() <= pair[1].top())
    );
    assert!(cx.debug_bounds("structure-placeholder").is_none());

    click(cx, "toggle-Structure");
    for (slot, content) in [
        "slot-Entity header",
        "slot-Brief",
        "slot-Field group",
        "slot-Children",
    ]
    .into_iter()
    .zip(bounds)
    {
        let area = cx.debug_bounds(slot).expect(slot);
        assert_eq!(area.left(), content.left());
        assert_eq!(area.right(), content.right());
        assert!(area.size.height > px(0.));
    }
    assert!(cx.debug_bounds("slot-Markdown").is_none());
    assert!(cx.debug_bounds("editor-Status").is_none());
    click(cx, "toggle-Composed");
    assert_eq!(parts.map(|part| cx.debug_bounds(part).expect(part)), bounds);
}

#[gpui::test]
fn field_errors_are_present_before_any_input_in_both_modes(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, super::FIELD_GROUP.name);
    gallery.update(cx, |g, cx| g.set_story(&super::FIELD_GROUP, 1, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("editor-Status").is_some());
    assert!(cx.debug_bounds("field-error").is_some());
    let step = cx.debug_bounds("field-Step").unwrap();
    click(cx, "toggle-Structure");
    assert!(cx.debug_bounds("slot-Number").is_some());
    assert!(cx.debug_bounds("mark-empty-Primary action").is_some());
    assert!(cx.debug_bounds("editor-Step").is_none());
    assert!(cx.debug_bounds("field-error").is_some());
    let structured = cx.debug_bounds("field-Step").unwrap();
    assert_eq!(
        (step.left(), step.right()),
        (structured.left(), structured.right())
    );
    click(cx, "toggle-Composed");
    assert_eq!(cx.debug_bounds("field-Step"), Some(step));
    gallery.update(cx, |g, cx| g.set_story(&super::FIELD_GROUP, 2, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("field-Step").is_some());
    assert!(cx.debug_bounds("editor-Step").is_none());
    assert!(cx.debug_bounds("field-error").is_none());
    assert!(cx.debug_bounds("mark-empty-Primary action").is_none());
}

#[gpui::test]
fn header_and_collection_preserve_the_selected_design(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, super::HEADER.name);
    for action in ["entity-parent", "toggle-refresh", "toggle-brief"] {
        click(cx, action);
        assert!(cx.debug_bounds("save-file").is_none());
        assert!(cx.debug_bounds("field-Intent").is_none());
    }
    gallery.update(cx, |g, cx| g.set_story(&super::HEADER, 1, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("external-source").is_some());
    assert!(cx.debug_bounds("save-file").is_none());

    gallery.update(cx, |g, cx| g.set_story(&super::CHILDREN, 0, cx));
    cx.run_until_parked();
    click(cx, "toggle-table-Components");
    click(cx, "add-child-Components");
    assert!(cx.debug_bounds("child-table-Components").is_some());
    assert!(cx.debug_bounds("child-name").is_none());
    gallery.update(cx, |g, cx| g.set_story(&super::CHILDREN, 1, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toggle-table-Components").is_some());
    assert!(cx.debug_bounds("child-table-Components").is_none());
}

#[gpui::test]
fn child_form_and_dialogs_open_in_place(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, super::CHILDREN.name);
    gallery.update(cx, |g, cx| g.set_story(&super::CHILDREN, 3, cx));
    cx.run_until_parked();
    let table = cx.debug_bounds("child-table-Components").unwrap();
    let input = cx.debug_bounds("child-name").unwrap();
    assert!(table.contains(&input.center()));
    click(cx, "save-child-name");
    assert_eq!(cx.debug_bounds("child-name"), Some(input));

    for (case, selector) in [(0, "child-destination"), (1, "keep-references")] {
        gallery.update(cx, |g, cx| g.set_story(&super::CHILD_DIALOG, case, cx));
        cx.run_until_parked();
        let dialog = cx.debug_bounds("dialog-panel").unwrap();
        assert!(dialog.contains(&cx.debug_bounds(selector).expect(selector).center()));
        assert!(cx.debug_bounds("incoming-0").is_some());
        click(cx, "dialog-confirm");
        assert_eq!(cx.debug_bounds("dialog-panel"), Some(dialog));
    }
}

#[gpui::test]
fn the_brief_keeps_its_disclosure_when_fields_are_replaced(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::BRIEF.name);
    let disclosure = cx.debug_bounds("toggle-brief").unwrap();
    let fields = cx.debug_bounds("field-group-Brief").unwrap();
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("toggle-brief"), Some(disclosure));
    let slot = cx.debug_bounds("slot-Brief fields").unwrap();
    assert_eq!(slot.origin, fields.origin);
    assert_eq!(slot.size.width, fields.size.width);
    assert!(cx.debug_bounds("field-Intent").is_none());
    assert!(cx.debug_bounds("entity-brief").is_some());
}

#[gpui::test]
fn a_field_keeps_its_sample_value_after_input(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::FIELD_EDITOR.name);
    cx.simulate_accessibility_activation();
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Replace payment action");
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains(crate::previews::entity_view::PAYMENT_ACTION));
    assert!(!tree.contains("Replace payment action"));
}

#[gpui::test]
fn edits_keep_the_document_visible_and_mark_the_tab_until_saved(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::SCENARIO.name);
    for (action, dirty, error) in [
        ("Enter 3a", true, true),
        ("Correct to 3", true, false),
        (super::SAVE, false, false),
        ("scenario-restart", false, false),
        ("Open brief", false, false),
        ("Allow guest payments", true, false),
        (super::SAVE, false, false),
        ("Edits proposed", false, false),
        ("Revision approved", false, false),
    ] {
        click(cx, action);
        assert_eq!(
            cx.debug_bounds("unsaved-Payment form").is_some(),
            dirty,
            "{action}"
        );
        assert_eq!(cx.debug_bounds("field-error").is_some(), error, "{action}");
        assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
        assert!(cx.debug_bounds("tab-Payment form").is_some());
        assert!(cx.debug_bounds("save-file").is_none());
        assert!(cx.debug_bounds("sidebar-Inspector").is_none());
        assert!(cx.debug_bounds("review-content").is_none());
    }
}
