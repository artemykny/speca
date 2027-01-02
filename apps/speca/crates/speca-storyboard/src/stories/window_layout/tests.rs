use crate::tests::{click, focus_story};
use gpui::{Modifiers, MouseButton, TestAppContext, point, px, size};

#[gpui::test]
fn resized_panes_keep_their_bounds_in_both_modes(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::STORY.name);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let panel = cx.debug_bounds("pane-Left sidebar").unwrap();
    let start = point(panel.right(), panel.center().y);
    let end = start + point(px(48.), px(0.));
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    let resized = cx.debug_bounds("pane-Left sidebar").unwrap();
    assert_eq!(resized.size.width, panel.size.width + px(48.));

    let parts = [
        "sidebar-Workspace",
        "entity-Design/Payment form",
        "right-sidebar",
    ];
    let bounds = parts.map(|label| cx.debug_bounds(label).expect(label));
    click(cx, "toggle-Structure");
    for (label, expected) in ["slot-Left sidebar", "slot-Document", "slot-Inspector"]
        .into_iter()
        .zip(bounds)
    {
        assert_eq!(cx.debug_bounds(label), Some(expected), "{label}");
    }
    click(cx, "toggle-Composed");
    assert_eq!(
        parts.map(|label| cx.debug_bounds(label).expect(label)),
        bounds
    );
    click(cx, "reset-preview");
    assert_eq!(cx.debug_bounds("pane-Left sidebar"), Some(panel));
}

#[gpui::test]
fn compact_layout_keeps_the_activity_bar_beside_the_visible_slot(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::STORY.name);
    cx.simulate_resize(size(px(680.), px(600.)));
    cx.run_until_parked();
    let bar = cx.debug_bounds("layout-activity-bar").unwrap();
    let stage = cx.debug_bounds("story-stage").unwrap();
    for (case, open) in [
        ("case-Sidebars open", true),
        ("case-Sidebars closed", false),
    ] {
        click(cx, case);
        let document = cx.debug_bounds("entity-Design/Payment form").unwrap();
        let sidebar = cx.debug_bounds("sidebar-Workspace");
        assert_eq!(sidebar.is_some(), open);
        assert!(cx.debug_bounds("right-sidebar").is_none());
        assert_eq!(sidebar.unwrap_or(document).left(), bar.right());
        assert_eq!(document.right(), stage.right());
        click(cx, "toggle-Structure");
        assert_eq!(cx.debug_bounds("layout-activity-bar"), Some(bar));
        assert_eq!(cx.debug_bounds("slot-Document"), Some(document));
        assert_eq!(cx.debug_bounds("slot-Left sidebar"), sidebar);
        assert!(cx.debug_bounds("slot-Inspector").is_none());
        click(cx, "toggle-Composed");
    }
}

#[gpui::test]
fn tab_states_show_their_indicators_without_opening_a_workspace(cx: &mut TestAppContext) {
    let (_, cx) = focus_story(cx, super::TAB_BAR.name);
    for (case, unsaved, locked, empty) in [
        ("case-Unsaved", true, false, false),
        ("case-Read-only", false, true, false),
        ("case-Empty", false, false, true),
        ("case-Default", false, false, false),
    ] {
        click(cx, case);
        assert_eq!(cx.debug_bounds("unsaved-Payment form").is_some(), unsaved);
        assert_eq!(cx.debug_bounds("branch-inspection").is_some(), locked);
        assert_eq!(cx.debug_bounds("tab-Payment form").is_none(), empty);
        assert!(cx.debug_bounds("new-tab").is_some());
        assert!(cx.debug_bounds("layout-activity-bar").is_none());
    }
}
