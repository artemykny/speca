use super::{CHANGES, ENTITY, REVIEW};
use crate::tests::{click, focus_story};
use gpui::{TestAppContext, px, size};

#[gpui::test]
fn workspace_chrome_does_not_navigate_or_change_screen_content(cx: &mut TestAppContext) {
    let (gallery, cx) = focus_story(cx, ENTITY.name);
    cx.simulate_resize(size(px(1160.), px(780.)));
    for (screen, page, sidebar) in [
        (&ENTITY, "entity-header", "sidebar-Workspace"),
        (&CHANGES, "propagation-page", "sidebar-Changes"),
        (&REVIEW, "review-content", "sidebar-Changes"),
    ] {
        gallery.update(cx, |g, cx| g.set_story(screen, 0, cx));
        cx.run_until_parked();
        let regions = [page, sidebar, "tab-Checkout", "agent-restore"];
        let initial = regions.map(|label| cx.debug_bounds(label).expect(label));
        for action in [
            "tab-Checkout",
            "close-Checkout",
            "new-tab",
            "toggle-Left sidebar",
            "activity-Branches",
            "agent-restore",
        ] {
            click(cx, action);
            assert_eq!(
                regions.map(|label| cx.debug_bounds(label).expect(label)),
                initial,
                "{} / {action}",
                screen.name
            );
        }
    }
}

#[gpui::test]
fn the_selected_file_tab_document_and_inspector_agree(cx: &mut TestAppContext) {
    let (_, cx) = crate::tests::open_case(cx, ENTITY.name, None);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    for role in ["TreeItem", "Tab", "Document", "Complementary"] {
        assert!(
            nodes.values().any(|node| {
                let aria = &node["aria"];
                aria["role"] == role
                    && aria["label"] == "Payment form"
                    && (!matches!(role, "TreeItem" | "Tab") || aria["selected"] == true)
            }),
            "Expected Payment form in {role}"
        );
    }
}
