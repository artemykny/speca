mod actions;
mod history;
mod local_branches;

use crate::{
    setup::Fixture,
    tests::{click, open},
};
use app::views::Activity;
use gpui::{TestAppContext, VisualTestContext, px};
use serde_json::Value;

fn property(cx: &mut VisualTestContext, label: &str, name: &str) -> Value {
    let json = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let tree: Value = serde_json::from_str(&json).unwrap();
    tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .find(|node| node["label"] == label && !node[name].is_null())
        .unwrap_or_else(|| panic!("Missing {name} for {label}"))[name]
        .clone()
}

#[gpui::test]
fn section_headers_and_rows_share_columns(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Commit));
    let mut bounds = |id| cx.debug_bounds(id).expect(id);
    let caret = bounds("disclosure-staged-Product").center().x;
    let title = bounds("tree-label-Staged Changes").left();
    let status = bounds("status-Checkout").center().x;
    for (arrow, label, action) in [
        (
            "disclosure-Staged Changes",
            "tree-label-Staged Changes",
            "unstage-all",
        ),
        ("disclosure-Changes", "tree-label-Changes", "stage-all"),
    ] {
        assert_eq!(bounds(arrow).center().x, caret);
        assert_eq!(bounds(label).left(), title);
        assert_eq!(bounds(action).center().x, status);
    }
}

#[gpui::test]
fn commit_and_dropdown_join_across_the_message_width(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Commit));
    let message = cx.debug_bounds("commit-message").unwrap();
    let commit = cx.debug_bounds("commit").unwrap();
    let options = cx.debug_bounds("commit-options").unwrap();
    assert_eq!(message.size.height, px(28.));
    assert_eq!(commit.size.height, message.size.height);
    assert_eq!(options.size.height, commit.size.height);
    assert_eq!(options.size.width, px(24.));
    assert_eq!(commit.left(), message.left());
    assert_eq!(commit.right(), options.left());
    assert_eq!(commit.top(), options.top());
    assert_eq!(options.right(), message.right());
}

#[gpui::test]
fn commit_includes_only_staged_files_and_clears_the_message(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Commit));
    cx.simulate_accessibility_activation();
    click(cx, "stage-Cart");
    assert_eq!(property(cx, "Product/Cart", "selected"), false);
    click(cx, "unstage-Cart");
    click(cx, "commit");
    assert!(cx.debug_bounds("unstage-Checkout").is_some());
    click(cx, "commit-message");
    cx.simulate_input("Review");
    click(cx, "commit");
    assert!(cx.debug_bounds("group-History").is_none());
    assert!(cx.debug_bounds("unstage-Checkout").is_none());
    assert!(cx.debug_bounds("stage-Cart").is_some());
    assert_eq!(property(cx, "Commit message", "value"), "");
    root.read_with(cx, |g, cx| {
        let repo = g.session().sidebar.repository.read(cx);
        assert_eq!(repo.history.last().unwrap().files, ["Product/Checkout"]);
    });
}

#[gpui::test]
fn staging_groups_and_commit_menu_track_the_current_files(cx: &mut TestAppContext) {
    let (root, cx) = open(cx, Fixture::Sidebar(Activity::Commit));
    click(cx, "staged-Product");
    assert!(cx.debug_bounds("file-Checkout").is_none());
    assert!(cx.debug_bounds("file-Cart").is_some());
    click(cx, "stage-all");
    assert!(cx.debug_bounds("unstage-Payment form").is_some());
    assert!(cx.debug_bounds("unstaged-Changes").is_none());
    click(cx, "unstage-all");
    assert!(cx.debug_bounds("staged-Staged Changes").is_none());
    click(cx, "commit-message");
    cx.simulate_input("Review all");
    click(cx, "commit-options");
    for row in ["menu-0-row-0", "menu-0-row-1"] {
        assert_eq!(cx.debug_bounds(row).unwrap().size.height, px(24.));
    }
    cx.simulate_keystrokes("end enter");
    assert!(cx.debug_bounds("commit-message").is_none());
    assert!(cx.debug_bounds("group-History").is_none());
    root.read_with(cx, |g, cx| {
        let repo = g.session().sidebar.repository.read(cx);
        assert_eq!(repo.history.last().unwrap().files.len(), 4);
    });
}

#[gpui::test]
fn shortcut_commits_staged_edits_only(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Sidebar(Activity::Commit));
    click(cx, "commit-message");
    cx.simulate_input("Guest checkout");
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-enter"
    } else {
        "ctrl-enter"
    });
    assert!(cx.debug_bounds("unstage-Checkout").is_none());
    assert!(cx.debug_bounds("stage-Cart").is_some());
}

#[gpui::test]
fn inspecting_commit_files_preserves_the_draft(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Workspace);
    cx.simulate_accessibility_activation();
    click(cx, "activity-Commit");
    assert!(cx.debug_bounds("branch-picker").is_none());
    click(cx, "commit-message");
    cx.simulate_input("Totals");
    let cart = cx.debug_bounds("file-Cart").unwrap();
    click(cx, "file-Checkout");
    assert_eq!(cx.debug_bounds("file-Cart"), Some(cart));
    assert_eq!(property(cx, "Product/Checkout", "selected"), true);
    click(cx, "activity-Branches");
    assert!(cx.debug_bounds("commit-message").is_none());
    click(cx, "history-Allow guest orders");
    assert!(cx.debug_bounds("history-file-5-Product/Orders").is_some());
    assert_eq!(property(cx, "Allow guest orders", "selected"), true);
    click(cx, "activity-Commit");
    click(cx, "commit");
    click(cx, "activity-Branches");
    assert!(cx.debug_bounds("history-Totals").is_some());
    click(cx, "history-Totals");
    assert!(cx.debug_bounds("history-file-6-Product/Checkout").is_some());
    assert!(cx.debug_bounds("history-file-6-Product/Orders").is_none());
    click(cx, "history-file-6-Product/Checkout");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    click(cx, "group-History");
    assert!(cx.debug_bounds("history-Totals").is_none());
    assert!(cx.debug_bounds("history-file-6-Product/Checkout").is_none());
}
