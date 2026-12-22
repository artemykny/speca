use super::{click, open};
use crate::examples::View;
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn version_control_matches_workspace_tree_spacing(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    let folder = cx.debug_bounds("tree-item-Product/").unwrap();
    let caret = cx.debug_bounds("disclosure-Product/").unwrap();
    let file = cx.debug_bounds("tree-item-Product/Cart").unwrap();
    click(cx, "activity-Commit");
    for (root, disclosure, child) in [
        (
            "staged-Product",
            "disclosure-staged-Product",
            "file-Checkout",
        ),
        (
            "unstaged-Product",
            "disclosure-unstaged-Product",
            "file-Cart",
        ),
    ] {
        let root = cx.debug_bounds(root).unwrap();
        let child = cx.debug_bounds(child).unwrap();
        assert_eq!(root.size, folder.size);
        assert_eq!(cx.debug_bounds(disclosure).unwrap().left(), caret.left());
        assert_eq!(child.left(), file.left());
        assert_eq!(child.size, file.size);
        assert_eq!(child.top() - root.bottom(), file.top() - folder.bottom());
    }
}

#[gpui::test]
fn file_selection_tabs_and_history_share_the_inspector(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1400.), px(800.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("status-Outdated").is_some());
    assert!(cx.debug_bounds("relation-Checkout").is_some());
    let viewport = cx.debug_bounds("entity-Design/Payment form").unwrap();
    assert_eq!(
        viewport.left(),
        cx.debug_bounds("sidebar-Workspace").unwrap().right()
    );
    assert_eq!(
        viewport.right(),
        cx.debug_bounds("right-sidebar").unwrap().left()
    );
    click(cx, "tree-item-Product/Cart");
    assert!(cx.debug_bounds("tab-Cart").is_some());
    assert_eq!(cx.debug_bounds("entity-Product/Cart"), Some(viewport));
    assert!(cx.debug_bounds("status-Fresh").is_some());
    assert!(cx.debug_bounds("relation-Cart drawer").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds("status-Outdated").is_some());
    click(cx, "Forward");
    click(cx, "tab-Receipt");
    assert!(cx.debug_bounds("relation-Order emails").is_some());
    click(cx, "tree-item-Product/Cart");
    click(cx, "close-Cart");
    assert!(cx.debug_bounds("tab-Cart").is_none());
    click(cx, "new-tab");
    assert!(cx.debug_bounds("right-sidebar").is_none());
    assert_eq!(cx.debug_bounds("Untitled 1"), Some(viewport));
    click(cx, "tree-item-Design/Payment form");
    assert!(cx.debug_bounds("tab-Untitled 1").is_none());
    assert!(cx.debug_bounds("status-Outdated").is_some());
}

#[gpui::test]
fn activity_switches_keep_both_sidebar_states_and_active_tab(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, View::Workspace);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let bounds = cx.debug_bounds("sidebar-Workspace").unwrap();
    assert_eq!(
        bounds.left(),
        cx.debug_bounds("layout-activity-bar").unwrap().right()
    );
    let right = cx.debug_bounds("right-sidebar").unwrap();
    click(cx, "tree-item-Product/");
    click(cx, "group-Depends on");
    for (activity, panel, item) in [
        ("activity-Plan", "sidebar-Plan", "select-Guest checkout"),
        ("activity-Changes", "sidebar-Changes", "select-Receipt"),
        ("activity-Commit", "sidebar-Commit", "file-Checkout"),
        (
            "activity-Branches",
            "sidebar-Branches",
            "history-Allow guest orders",
        ),
    ] {
        click(cx, activity);
        assert_eq!(cx.debug_bounds(panel), Some(bounds));
        click(cx, item);
        if activity == "activity-Plan" {
            assert_eq!(cx.debug_bounds("plan-outline"), Some(right));
            assert!(cx.debug_bounds("plan-Guest checkout").is_some());
            click(cx, "close-Plan");
        }
        assert_eq!(cx.debug_bounds("right-sidebar"), Some(right));
        assert!(cx.debug_bounds("status-Outdated").is_some());
        assert!(cx.debug_bounds("relation-Checkout").is_none());
    }
    click(cx, "activity-Workspace");
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    click(cx, "toggle-Left sidebar");
    assert!(cx.debug_bounds("sidebar-Workspace").is_none());
    assert_eq!(cx.debug_bounds("right-sidebar"), Some(right));
    click(cx, "toggle-Left sidebar");
    assert_eq!(cx.debug_bounds("sidebar-Workspace"), Some(bounds));
}

#[gpui::test]
fn workspace_without_services_shows_only_the_supplied_branch(cx: &mut TestAppContext) {
    use app::{
        WorkspaceScreen,
        entities::Catalog,
        models::branches::{Branch, Branches},
        views::left_sidebar::Sidebar,
    };
    use components::Theme;
    use std::collections::BTreeMap;

    let (screen, cx) = cx.add_window_view(|window, cx| {
        let branches = Branches::new(27, BTreeMap::from([(27, Branch::new("local", true))]));
        let sidebar = Sidebar::new(branches, Catalog::default(), cx);
        let screen = WorkspaceScreen::new(sidebar, 27, None, Theme::light(), cx);
        screen.bind_window(window, cx);
        screen
    });
    cx.simulate_resize(size(px(1400.), px(820.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("No open tabs").is_some());
    let chat = screen.read_with(cx, |screen, cx| {
        assert_eq!(screen.sidebar.branches(cx), [(27, &[][..])]);
        assert!(
            screen
                .session()
                .inspector
                .read(cx)
                .catalog()
                .entries
                .is_empty()
        );
        let repository = screen.session().sidebar.repository.read(cx);
        assert!(repository.changes.is_empty() && repository.history.is_empty());
        assert!(repository.actions.is_none());
        screen.session().agent.chat()
    });
    chat.update(cx, |chat, cx| chat.submit("Hello", cx));
    cx.run_until_parked();
    chat.read_with(cx, |chat, _| {
        assert!(chat.conversation().runs.is_empty());
        assert_eq!(chat.draft().prompt, "Hello");
    });
}
