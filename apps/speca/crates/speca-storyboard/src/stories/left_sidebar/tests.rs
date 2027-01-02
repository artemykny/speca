use super::{
    ACTIVATE, BRANCH_ERROR, BRANCHES, CHANGES, COMMIT, COMMIT_FILES, COMMIT_SCENARIO, HISTORY,
    MERGE, MERGE_SCENARIO, NEW_BRANCH, WORKSPACE,
};
use crate::tests::{click, focus_story};
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn activation_keeps_the_selected_branch_and_history_in_place(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, ACTIVATE.name);
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let regions = [
        "tree-selection-local-guest-checkout",
        "history-Validate payment fields",
    ];
    let bounds = regions.map(|label| cx.debug_bounds(label).unwrap());
    for (action, expected, status) in [
        ("Right-click guest-checkout", "menu-0-row-0", "Inactive"),
        ("Activation fails", "retry-activation", "Inactive"),
        ("Retry", "scenario-end", "Active"),
        ("scenario-restart", "Right-click guest-checkout", "Inactive"),
        ("Right-click guest-checkout", "menu-0-row-0", "Inactive"),
        ("Activate", "scenario-end", "Active"),
    ] {
        click(cx, action);
        assert!(cx.debug_bounds(expected).is_some(), "{expected}");
        assert_eq!(regions.map(|label| cx.debug_bounds(label).unwrap()), bounds);
        assert!(cx.debug_bounds("layout-activity-bar").is_none());
        let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        assert!(
            tree["nodes"].as_object().unwrap().values().any(|node| {
                let aria = &node["aria"];
                aria["label"] == "guest-checkout" && aria["description"] == status
            }),
            "{action}"
        );
    }
}

#[gpui::test]
fn committing_both_files_ends_in_the_clean_commit_sidebar(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, COMMIT_SCENARIO.name);
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let sidebar = cx.debug_bounds("sidebar-Commit").unwrap();
    for label in ["stage-Payment form", "stage-Receipt"] {
        assert!(cx.debug_bounds(label).is_some(), "{label}");
    }
    for action in ["Stage both files", "Omit message", "Add message"] {
        click(cx, action);
        assert_eq!(cx.debug_bounds("sidebar-Commit"), Some(sidebar));
        assert_eq!(
            cx.debug_bounds("commit-error").is_some(),
            action == "Omit message"
        );
        for label in ["unstage-Payment form", "unstage-Receipt", "commit-message"] {
            assert!(cx.debug_bounds(label).is_some(), "{label}");
        }
    }
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(tree.contains("Allow guest checkout"));
    click(cx, "Commit");
    assert_eq!(cx.debug_bounds("sidebar-Commit"), Some(sidebar));
    assert!(cx.debug_bounds("commit-clean").is_some());
    assert!(cx.debug_bounds("commit-files").is_none());
    assert!(cx.debug_bounds("commit-message").is_none());
    assert!(cx.debug_bounds("scenario-end").is_some());
}

#[gpui::test]
fn merge_dialog_and_error_stay_over_the_same_window(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, MERGE_SCENARIO.name);
    for width in [820., 1220.] {
        cx.simulate_resize(size(px(width), px(720.)));
        cx.run_until_parked();
        click(cx, "scenario-restart");
        let stage = cx.debug_bounds("story-stage").unwrap();
        let regions = ["sidebar-Branches", "slot-Document"];
        let bounds = regions.map(|label| cx.debug_bounds(label).unwrap());
        assert!(
            bounds[0].size.width >= px(148.),
            "Branches too narrow at {width}: {bounds:?}"
        );
        for label in [
            "history-Allow guest checkout",
            "history-file-3-Design/Payment form",
            "history-file-3-Design/Receipt",
        ] {
            assert!(cx.debug_bounds(label).is_some(), "{label}");
        }
        for (action, expected, overlay) in [
            ("Merge branch", "merge-target", true),
            ("Cancel merge", "tree-selection-local-guest-checkout", false),
            ("Merge branch", "merge-target", true),
            ("Merge fails", "merge-error", true),
            ("Retry merge", "tree-selection-local-main", false),
        ] {
            click(cx, action);
            assert_eq!(regions.map(|label| cx.debug_bounds(label).unwrap()), bounds);
            assert!(cx.debug_bounds(expected).is_some(), "{action}");
            let dialog = cx.debug_bounds("dialog-panel");
            assert_eq!(dialog.is_some(), overlay, "{action}");
            if let Some(panel) = dialog {
                assert!(stage.contains(&panel.origin) && stage.contains(&panel.bottom_right()));
            }
        }
        assert!(
            cx.debug_bounds("history-Merge guest-checkout into main")
                .is_some()
        );
    }
}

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
