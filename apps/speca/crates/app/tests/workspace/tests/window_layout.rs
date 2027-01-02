use super::{click, open};
use crate::setup::Fixture;
use app::{
    WorkspaceScreen,
    views::window_layout::{ACTIVITY_BAR_WIDTH, Navigation},
};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};

fn workspace(cx: &mut TestAppContext) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (screen, cx) = open(cx, Fixture::Workspace);
    screen.update(cx, |g, cx| {
        g.session().navigation.update(cx, |nav, _| {
            *nav = Navigation::new(&["Product/Cart", "Product/Checkout", "Product/Orders"]);
        });
        cx.notify();
    });
    (screen, cx)
}

#[cfg(target_os = "macos")]
#[gpui::test]
fn window_buttons_stay_in_place_when_the_sidebar_closes(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let origin = cx.debug_bounds("speca").unwrap().origin;
    for _ in 0..2 {
        let lights = cx.debug_bounds("window-buttons").unwrap();
        assert_eq!(lights.origin - origin, point(px(16.), px(11.)));
        assert_eq!(lights.size, size(px(60.), px(14.)));
        let toggle = cx.debug_bounds("toggle-Left sidebar").unwrap();
        assert_eq!(toggle.center() - origin, point(px(104.), px(19.)));
        assert_eq!(
            cx.debug_bounds("new-tab").unwrap().center().y,
            toggle.center().y
        );
        click(cx, "toggle-Left sidebar");
    }
}

#[gpui::test]
fn sidebars_span_the_window_and_restore_their_widths(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let stage = cx.debug_bounds("speca").unwrap();
    for tab in ["tab-Cart", "tab-Checkout", "tab-Orders"] {
        assert_eq!(cx.debug_bounds(tab).unwrap().size, size(px(152.), px(28.)));
    }
    assert_eq!(
        cx.debug_bounds("close-Cart").unwrap().size,
        size(px(20.), px(20.))
    );
    assert_eq!(
        cx.debug_bounds("activity-Workspace").unwrap().size,
        size(px(26.), px(26.))
    );
    assert_eq!(
        cx.debug_bounds("new-tab").unwrap().size,
        size(px(28.), px(28.))
    );
    let bar = cx.debug_bounds("layout-activity-bar").unwrap();
    assert_eq!(bar.left(), stage.left());
    assert_eq!(bar.size.width, px(ACTIVITY_BAR_WIDTH));
    assert_eq!(
        bar.right(),
        cx.debug_bounds("sidebar-Workspace").unwrap().left()
    );
    for name in [
        "layout-activity-bar",
        "sidebar-Workspace",
        "entity-Product/Cart",
        "right-sidebar",
    ] {
        let region = cx.debug_bounds(name).unwrap();
        assert_eq!(region.top(), stage.top() + px(38.));
        assert_eq!(region.bottom(), stage.bottom());
    }
    for (toggle, panel, content, other, delta) in [
        (
            "toggle-Left sidebar",
            "pane-Left sidebar",
            "sidebar-Workspace",
            "pane-Right sidebar",
            48.,
        ),
        (
            "toggle-Right sidebar",
            "pane-Right sidebar",
            "right-sidebar",
            "pane-Left sidebar",
            -48.,
        ),
    ] {
        let fixed = cx.debug_bounds(other).unwrap();
        let initial = cx.debug_bounds(panel).unwrap();
        let content_width = cx.debug_bounds(content).unwrap().size.width;
        assert_eq!(initial.top(), stage.top());
        assert_eq!(initial.bottom(), stage.bottom());
        let center = cx.debug_bounds("entity-Product/Cart").unwrap();
        let x = if delta > 0. {
            center.left()
        } else {
            center.right()
        };
        let start = point(x, center.center().y);
        let end = start + point(px(delta), px(0.));
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        let resized = cx.debug_bounds(panel).unwrap();
        assert_eq!(resized.size.width, initial.size.width + px(48.));
        click(cx, toggle);
        assert!(cx.debug_bounds(panel).is_none());
        assert_eq!(cx.debug_bounds("layout-activity-bar"), Some(bar));
        assert_eq!(cx.debug_bounds(other), Some(fixed));
        assert_eq!(
            cx.debug_bounds("entity-Product/Cart").unwrap().size.width,
            center.size.width + content_width
        );
        click(cx, toggle);
        assert_eq!(cx.debug_bounds(panel), Some(resized));
    }
}

#[gpui::test]
fn activity_bar_switches_and_restores_views_without_navigating(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    click(cx, "tab-Checkout");
    let sidebar = cx.debug_bounds("sidebar-Workspace").unwrap();
    let right = cx.debug_bounds("right-sidebar").unwrap();
    click(cx, "activity-Changes");
    assert_eq!(cx.debug_bounds("sidebar-Changes"), Some(sidebar));
    cx.simulate_keystrokes("tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert_eq!(cx.debug_bounds("sidebar-Commit"), Some(sidebar));
    click(cx, "activity-Commit");
    assert!(cx.debug_bounds("pane-Left sidebar").is_none());
    click(cx, "toggle-Left sidebar");
    assert_eq!(cx.debug_bounds("sidebar-Commit"), Some(sidebar));
    click(cx, "toggle-Left sidebar");
    click(cx, "activity-Branches");
    assert_eq!(cx.debug_bounds("sidebar-Branches"), Some(sidebar));
    assert_eq!(cx.debug_bounds("right-sidebar"), Some(right));
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
}

#[gpui::test]
fn navigation_moves_into_the_header_without_losing_tabs(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    click(cx, "tab-Checkout");
    click(cx, "Back");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    click(cx, "Forward");
    click(cx, "toggle-Left sidebar");
    click(cx, "toggle-Right sidebar");
    assert!(cx.debug_bounds("pane-Left sidebar").is_none());
    assert!(cx.debug_bounds("pane-Right sidebar").is_none());
    let tabs = cx.debug_bounds("layout-tabs").unwrap();
    assert!(cx.debug_bounds("toggle-Left sidebar").unwrap().right() <= tabs.left());
    assert!(
        cx.debug_bounds("new-tab").unwrap().right()
            <= cx.debug_bounds("toggle-Right sidebar").unwrap().left()
    );
    let document = cx.debug_bounds("entity-Product/Checkout").unwrap();
    assert_eq!(
        document.left(),
        cx.debug_bounds("layout-activity-bar").unwrap().right()
    );
    assert_eq!(document.right(), cx.debug_bounds("speca").unwrap().right());
    click(cx, "new-tab");
    assert!(cx.debug_bounds("Untitled 1").is_some());
    click(cx, "toggle-Left sidebar");
    click(cx, "tab-Orders");
    assert!(cx.debug_bounds("entity-Product/Orders").is_some());
}

#[gpui::test]
fn closing_tabs_keeps_selection_and_history_valid(cx: &mut TestAppContext) {
    let (_, cx) = workspace(cx);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();

    click(cx, "tab-Cart");
    cx.simulate_keystrokes("left");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    cx.simulate_keystrokes("right right right");
    assert!(cx.debug_bounds("entity-Product/Orders").is_some());
    cx.simulate_keystrokes("left");
    click(cx, "close-Cart");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("tab-Cart").is_none());
    click(cx, "new-tab");
    click(cx, "tab-Orders");
    click(cx, "close-Orders");
    assert!(cx.debug_bounds("Untitled 1").is_some());
    click(cx, "Back");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    assert!(cx.debug_bounds("Back").is_none());
    click(cx, "Forward");
    click(cx, "close-Untitled 1");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "close-Checkout");
    assert!(cx.debug_bounds("No open tabs").is_some());
    click(cx, "new-tab");
    assert!(cx.debug_bounds("Untitled 2").is_some());
    assert!(cx.debug_bounds("Back").is_none());
}

#[gpui::test]
fn narrow_window_scrolls_document_tabs_and_keeps_both_toggles_accessible(cx: &mut TestAppContext) {
    let (root, cx) = workspace(cx);
    cx.simulate_resize(size(px(560.), px(600.)));
    root.update(cx, |g, cx| {
        g.right_width = Some(400.);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("pane-Left sidebar").is_some());
    assert!(cx.debug_bounds("pane-Right sidebar").is_none());
    click(cx, "new-tab");
    assert!(cx.debug_bounds("Untitled 1").is_some());
    click(cx, "toggle-Right sidebar");
    assert!(cx.debug_bounds("pane-Left sidebar").is_none());
    assert!(cx.debug_bounds("pane-Right sidebar").is_some());
    let left = cx.debug_bounds("toggle-Left sidebar").unwrap();
    let tabs = cx.debug_bounds("tab-Untitled 1").unwrap();
    let add = cx.debug_bounds("new-tab").unwrap();
    assert_eq!(add.size, size(px(28.), px(28.)));
    assert!(left.right() <= tabs.left() && tabs.right() <= add.left());
    assert!(cx.debug_bounds("tab-Cart").unwrap().left() < tabs.left());
    assert!(add.right() <= cx.debug_bounds("pane-Right sidebar").unwrap().left() - px(6.));
    click(cx, "tab-Untitled 1");
    cx.simulate_keystrokes("home");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
    let first = cx.debug_bounds("tab-Cart").unwrap();
    assert!(left.right() <= first.left() && first.right() <= add.left());
    click(cx, "close-Cart");
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
    click(cx, "toggle-Right sidebar");
    assert_eq!(
        cx.debug_bounds("entity-Product/Checkout")
            .unwrap()
            .size
            .width,
        cx.debug_bounds("speca").unwrap().size.width - px(ACTIVITY_BAR_WIDTH)
    );
    click(cx, "toggle-Right sidebar");
    click(cx, "activity-Changes");
    assert!(cx.debug_bounds("sidebar-Changes").is_some());
    assert!(cx.debug_bounds("pane-Right sidebar").is_none());
    assert!(cx.debug_bounds("entity-Product/Checkout").is_some());
}

#[gpui::test]
fn result_tabs_keep_independent_content_and_their_source_in_the_inspector(cx: &mut TestAppContext) {
    use app::views::window_layout::open_result;
    use gpui::{InteractiveElement, IntoElement, div};

    let (screen, cx) = workspace(cx);
    cx.simulate_resize(size(px(1400.), px(780.)));
    let launch = |cx: &mut VisualTestContext, source| {
        screen.update(cx, |g, cx| {
            open_result(
                g,
                source,
                "Report",
                move |_, id, _, _| {
                    div()
                        .debug_selector(move || format!("report-{source}-{id}"))
                        .into_any_element()
                },
                cx,
            );
        });
        cx.run_until_parked();
    };
    launch(cx, "Product/Cart");
    assert!(cx.debug_bounds("report-Product/Cart-1").is_some());
    assert!(cx.debug_bounds("relation-Cart drawer").is_some());
    launch(cx, "Design/Payment form");
    assert!(cx.debug_bounds("report-Design/Payment form-2").is_some());
    assert!(cx.debug_bounds("relation-Card selector").is_some());
    launch(cx, "Design/Payment form");
    assert!(cx.debug_bounds("result-3").is_some());
    click(cx, "close-Report #3");
    assert!(cx.debug_bounds("result-2").is_some());
    click(cx, "tab-Report #1");
    assert!(cx.debug_bounds("report-Product/Cart-1").is_some());
    assert!(cx.debug_bounds("report-Design/Payment form-2").is_none());
    assert!(cx.debug_bounds("relation-Cart drawer").is_some());
    click(cx, "tab-Cart");
    assert!(cx.debug_bounds("entity-Product/Cart").is_some());
}
