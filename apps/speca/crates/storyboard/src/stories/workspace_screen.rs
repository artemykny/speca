use super::{
    agentic_chat::workspace,
    entity_view, left_sidebar, right_sidebar,
    window_layout::{self, Page, Pane},
};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::Icon;
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub(super) const STORY: Story = Story::page(
    Section::Screens,
    "Workspace screen",
    Icon::Sidebar,
    "Edit entities and ask the workspace agent in a popup or tab. Responses are simulated.",
    render,
);

fn render(g: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    workspace::mark_seen(g, cx);
    window_layout::render_with(
        g,
        left_sidebar::branches::tabs(g, cx),
        Some(272.),
        pane,
        Some(workspace::overlay),
        cx,
    )
}

fn pane(g: &Gallery, pane: Pane, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let panel = match pane {
        Pane::Left { name, path, .. } => {
            left_sidebar::panel(g, name, path, window_layout::open_file, window, cx)
        }
        Pane::Center(Page::Agent) => workspace::tab(cx),
        Pane::Center(Page::Entity(file)) => entity_view::panel(
            g,
            file,
            window_layout::open_file,
            workspace::mode(g, cx).inset(g, cx),
            window,
            cx,
        ),
        Pane::Center(Page::Placeholder(content)) => content,
        Pane::Right(path) => match path {
            Some(path) => right_sidebar::panel(g, path, window, cx),
            None => div().size_full().bg(g.theme.sidebar).into_any_element(),
        },
    };
    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .child(panel)
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{stories::left_sidebar::click, tests::focus_story};
    use gpui::{TestAppContext, px, size};

    #[gpui::test]
    fn version_control_matches_workspace_tree_spacing(cx: &mut TestAppContext) {
        let (_, cx) = focus_story(cx, STORY.name);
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
        let (_, cx) = focus_story(cx, STORY.name);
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
        let (_, cx) = focus_story(cx, STORY.name);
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
}

#[cfg(all(test, debug_assertions))]
mod agent_tests;

#[cfg(all(test, debug_assertions))]
mod branch_tests;
