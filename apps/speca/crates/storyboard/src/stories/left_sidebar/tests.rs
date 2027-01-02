use super::{
    BRANCH_ERROR, BRANCHES, CHANGES, COMMIT, COMMIT_FILES, HISTORY, MERGE, NEW_BRANCH, WORKSPACE,
};
use crate::tests::{click, focus_story};
use gpui::{TestAppContext, px};

#[gpui::test]
fn workspace_exposes_its_two_immediate_regions(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, WORKSPACE.name);
    let regions = ["active-branches", "sidebar-files"];
    let bounds = regions.map(|name| cx.debug_bounds(name).expect(name));
    let selected = cx
        .debug_bounds("tree-selection-Design/Payment form")
        .unwrap();
    click(cx, "tree-item-Product/Cart");
    click(cx, "tree-item-branch-saved-carts");
    assert_eq!(
        cx.debug_bounds("tree-selection-Design/Payment form"),
        Some(selected)
    );
    click(cx, "toggle-Structure");
    assert!(cx.debug_bounds("heading-Active branches").is_some());
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    for (slot, content) in ["slot-Branch list", "slot-File tree"]
        .into_iter()
        .zip(bounds)
    {
        assert_eq!(cx.debug_bounds(slot), Some(content));
    }
    click(cx, "toggle-Composed");
    assert_eq!(
        regions.map(|name| cx.debug_bounds(name).expect(name)),
        bounds
    );
}

#[gpui::test]
fn changes_preserve_the_iteration_when_replacing_the_toolbar(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, CHANGES.name);
    let row = cx.debug_bounds("select-Payment form").unwrap();
    for target in [
        "group-Iteration 2",
        "select-Cart drawer",
        "propagation-open",
    ] {
        click(cx, target);
        assert_eq!(cx.debug_bounds("select-Payment form"), Some(row));
    }
    click(cx, "toggle-Structure");
    assert!(cx.debug_bounds("slot-Propagation action").is_some());
    assert!(cx.debug_bounds("propagation-open").is_none());
    assert_eq!(cx.debug_bounds("select-Payment form"), Some(row));
    click(cx, "case-Empty");
    assert!(cx.debug_bounds("changes-empty").is_some());
    assert!(cx.debug_bounds("change-status-Payment form").is_none());
    click(cx, "toggle-Composed");
    assert!(cx.debug_bounds("changes-empty").is_some());
}

#[gpui::test]
fn commit_form_and_staging_controls_leave_files_unchanged(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, COMMIT.name);
    let staged = cx.debug_bounds("unstage-Checkout").unwrap();
    for target in ["commit", "unstage-Checkout", "stage-all"] {
        click(cx, target);
        assert_eq!(cx.debug_bounds("unstage-Checkout"), Some(staged));
        assert!(cx.debug_bounds("stage-Cart").is_some());
    }
    click(cx, "case-Invalid message");
    let warning = cx.debug_bounds("commit-error").unwrap();
    let files = cx.debug_bounds("commit-files").unwrap();
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("slot-Commit files"), Some(files));
    assert!(cx.debug_bounds("stage-Cart").is_none());
    assert_eq!(cx.debug_bounds("commit-error"), Some(warning));
    gallery.update(cx, |g, cx| g.set_story(&COMMIT_FILES, 2, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("commit-clean").is_some());
    assert!(cx.debug_bounds("commit-message").is_none());
}

#[gpui::test]
fn branch_views_open_at_the_selected_state(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, BRANCHES.name);
    let current = cx
        .debug_bounds("tree-selection-local-guest-checkout")
        .unwrap();
    let history = cx.debug_bounds("commit-history").unwrap();
    click(cx, "tree-item-local-saved-carts");
    click(cx, "new-branch");
    assert!(cx.debug_bounds("branch-name").is_none());
    assert_eq!(
        cx.debug_bounds("tree-selection-local-guest-checkout"),
        Some(current)
    );
    click(cx, "toggle-Structure");
    assert_eq!(cx.debug_bounds("slot-Commit history"), Some(history));
    assert!(cx.debug_bounds("group-History").is_none());
    assert_eq!(
        cx.debug_bounds("tree-selection-local-guest-checkout"),
        Some(current)
    );
    gallery.update(cx, |g, cx| g.set_story(&HISTORY, 1, cx));
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("history-file-5-Product/Checkout")
            .unwrap()
            .size
            .height,
        px(22.)
    );
    assert!(cx.debug_bounds("group-Local branches").is_none());
}

#[gpui::test]
fn branch_errors_show_the_message_and_action_immediately(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, BRANCH_ERROR.name);
    for (story, case, message, action) in [
        (&BRANCH_ERROR, 0, "activation-error", "retry-activation"),
        (&BRANCH_ERROR, 1, "removal-error", "retry-removal"),
        (&NEW_BRANCH, 1, "branch-error", "dialog-confirm"),
        (&MERGE, 1, "merge-error", "dialog-confirm"),
    ] {
        gallery.update(cx, |g, cx| g.set_story(story, case, cx));
        cx.run_until_parked();
        let bounds = cx.debug_bounds(message).expect(message);
        let stage = cx.debug_bounds("story-stage").unwrap();
        assert!(stage.contains(&bounds.center()));
        assert!(stage.contains(&cx.debug_bounds(action).expect(action).center()));
        click(cx, action);
        assert_eq!(cx.debug_bounds(message), Some(bounds));
        assert!(cx.debug_bounds("sidebar-navigation").is_none());
    }
}
