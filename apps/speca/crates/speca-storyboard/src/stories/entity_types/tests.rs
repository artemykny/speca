use super::{DEFINITION, MEMBERS, PACKAGES, SCENARIO, SOURCE, UPDATE};
use crate::tests::{click, focus_story};
use gpui::TestAppContext;

#[gpui::test]
fn package_review_stays_in_the_packages_document(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, SCENARIO.name);
    let document = cx.debug_bounds("package-document").unwrap();
    for (choice, visible) in [
        ("Type still in use", "Blockers-Entity types/Feature"),
        ("Cancel", "update-Writing"),
        ("Review update", "apply-update"),
        ("Cancel", "update-Writing"),
        ("Review update", "apply-update"),
        ("Apply update", "open-type-Milestone"),
    ] {
        click(cx, choice);
        assert_eq!(cx.debug_bounds("package-document"), Some(document));
        assert!(cx.debug_bounds(visible).is_some(), "{choice}");
        assert!(cx.debug_bounds("type-member-Steps").is_none());
    }
    assert!(cx.debug_bounds("update-Writing").is_none());
    assert!(cx.debug_bounds("scenario-end").is_some());
}

#[gpui::test]
fn definition_keeps_its_controls_around_the_table_slots(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, DEFINITION.name);
    let add = cx.debug_bounds("type-add-Brief fields").unwrap();
    assert!(cx.debug_bounds("type-member-Intent").is_some());
    click(cx, "type-add-Brief fields");
    assert!(cx.debug_bounds("member-name").is_none());
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("type-add-Brief fields"), Some(add));
    for label in ["slot-Brief fields", "slot-Content fields", "slot-Children"] {
        assert!(cx.debug_bounds(label).is_some(), "{label}");
    }
    assert!(cx.debug_bounds("type-member-Intent").is_none());
    click(cx, "case-Read-only");
    assert!(cx.debug_bounds("type-add-Brief fields").is_none());
    assert!(cx.debug_bounds("slot-Brief fields").is_some());
    click(cx, "toggle-Composed");
    assert!(cx.debug_bounds("type-member-Intent").is_some());
    assert!(cx.debug_bounds("remove-type").is_none());
}

#[gpui::test]
fn member_tables_stand_alone_without_an_editor(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, MEMBERS.name);
    assert!(cx.debug_bounds("type-member-Summary").is_some());
    click(cx, "type-member-Labels");
    assert!(cx.debug_bounds("member-name").is_none());
    click(cx, "case-Children");
    assert!(cx.debug_bounds("type-member-Steps").is_some());
    assert!(cx.debug_bounds("type-member-Summary").is_none());
    click(cx, "case-Empty");
    let add = cx.debug_bounds("type-add-Content fields").unwrap();
    let empty = cx.debug_bounds("empty-type-members").unwrap();
    assert!(empty.top() >= add.bottom());
    click(cx, "type-add-Content fields");
    assert_eq!(cx.debug_bounds("empty-type-members"), Some(empty));
}

#[gpui::test]
fn package_actions_leave_the_list_in_place(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, PACKAGES.name);
    let feature = cx.debug_bounds("open-type-Feature").unwrap();
    for target in ["open-type-Feature", "install-package", "update-Writing"] {
        click(cx, target);
        assert_eq!(cx.debug_bounds("open-type-Feature"), Some(feature));
        assert!(cx.debug_bounds("package-source").is_none());
        assert!(cx.debug_bounds("apply-update").is_none());
    }
}

#[gpui::test]
fn package_source_shows_each_form_and_error_immediately(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, SOURCE.name);
    assert!(cx.debug_bounds("marketplace-package").is_some());
    click(cx, "dialog-confirm");
    assert!(cx.debug_bounds("marketplace-package").is_some());
    click(cx, "case-Git repository");
    assert!(cx.debug_bounds("marketplace-package").is_none());
    assert!(cx.debug_bounds("git-url").is_some());
    assert!(cx.debug_bounds("git-path").is_some());
    assert!(cx.debug_bounds("package-not-found").is_none());
    click(cx, "case-Not found");
    assert!(cx.debug_bounds("package-not-found").is_some());
}

#[gpui::test]
fn blocked_update_keeps_the_report_visible_without_applying_changes(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, UPDATE.name);
    assert!(cx.debug_bounds("update-blocked").is_none());
    click(cx, "case-Blocked");
    let warning = cx.debug_bounds("update-blocked").unwrap();
    for target in [
        "apply-update",
        "Blockers-Entity types/Feature",
        "cancel-update",
    ] {
        click(cx, target);
        assert_eq!(cx.debug_bounds("update-blocked"), Some(warning));
    }
    click(cx, "toggle-Structure");
    assert!(cx.debug_bounds("slot-Impact report").is_some());
    assert!(cx.debug_bounds("update-blocked").is_none());
    click(cx, "toggle-Composed");
    assert_eq!(cx.debug_bounds("update-blocked"), Some(warning));
}
