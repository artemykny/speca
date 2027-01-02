use super::{click, open};
use crate::setup::Fixture;
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};

fn workspace(cx: &mut TestAppContext, width: f32, height: f32) -> &mut VisualTestContext {
    let (_, cx) = open(cx, Fixture::Workspace);
    cx.simulate_resize(size(px(width), px(height)));
    cx.run_until_parked();
    click(cx, "agent-restore");
    cx
}

fn assert_text(cx: &mut VisualTestContext, field: &'static str, text: &str) {
    click(cx, field);
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(text)
    );
}

#[gpui::test]
fn popup_fits_the_document_and_can_resize_over_the_workspace(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, Fixture::Workspace);
    assert!(cx.debug_bounds("agent-popup").is_none());
    click(cx, "agent-restore");
    for (width, height) in [(1300., 820.), (820., 560.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.run_until_parked();
        let page = cx.debug_bounds("entity-Design/Payment form").unwrap();
        let popup = cx.debug_bounds("agent-popup").unwrap();
        assert!((popup.center().x - page.center().x).abs() <= px(1.));
        assert!(popup.left() >= page.left() && popup.right() <= page.right());
        assert!(popup.top() > page.top() && popup.bottom() <= page.bottom());
        assert!(page.bottom() - popup.bottom() < px(40.));
        assert!(cx.debug_bounds("agent-expand").is_none());
        for id in [
            "prompt-editor",
            "prompt-send",
            "agent-open-tab",
            "agent-minimize",
        ] {
            let control = cx.debug_bounds(id).expect(id);
            assert!(popup.contains(&control.center()), "{id} outside the popup");
        }

        drag(cx, "agent-resize-right", 160., -120.);
        let resized = cx.debug_bounds("agent-popup").unwrap();
        assert_eq!(resized.bottom_left(), popup.bottom_left());
        assert!(resized.size.width > popup.size.width && resized.size.height > popup.size.height);
        assert!(resized.size.width <= px(width) && resized.size.height <= px(height));
        reset_popup(cx);
        assert_eq!(cx.debug_bounds("agent-popup"), Some(popup));
        assert_eq!(cx.debug_bounds("entity-Design/Payment form"), Some(page));
    }
}

#[gpui::test]
fn agent_tab_preserves_the_document_and_inspector_through_navigation(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1300., 820.);
    let inspector = cx.debug_bounds("right-sidebar").unwrap();
    click(cx, "editor-Primary action");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Place order");
    click(cx, "toggle-brief");
    click(cx, "group-Depends on");
    click(cx, "agent-open-tab");
    assert!(cx.debug_bounds("tab-Agent").is_some());
    assert!(cx.debug_bounds("agent-tab").is_some());
    assert!(cx.debug_bounds("agent-popup").is_none());
    assert_eq!(cx.debug_bounds("right-sidebar"), Some(inspector));
    assert!(cx.debug_bounds("status-Outdated").is_some());
    assert!(cx.debug_bounds("relation-Checkout").is_none());

    click(cx, "tab-Receipt");
    assert!(cx.debug_bounds("relation-Order emails").is_some());
    assert!(cx.debug_bounds("agent-popup").is_none());
    click(cx, "Back");
    assert!(cx.debug_bounds("agent-tab").is_some());
    click(cx, "agent-dock");
    assert!(cx.debug_bounds("tab-Agent").is_none());
    assert!(cx.debug_bounds("agent-popup").is_some());
    assert!(cx.debug_bounds("field-Intent").is_some());
    assert!(cx.debug_bounds("relation-Checkout").is_none());
    click(cx, "group-Depends on");
    assert!(cx.debug_bounds("relation-Checkout").is_some());
    click(cx, "toggle-brief");
    assert_text(cx, "editor-Primary action", "Place order");

    click(cx, "Forward");
    assert!(cx.debug_bounds("entity-Design/Receipt").is_some());
    click(cx, "agent-open-tab");
    click(cx, "close-Agent");
    assert!(cx.debug_bounds("entity-Design/Receipt").is_some());
    assert!(cx.debug_bounds("agent-popup").is_some());
}

#[gpui::test]
fn draft_can_be_sent_after_minimizing_resizing_and_docking(cx: &mut TestAppContext) {
    let cx = workspace(cx, 820., 560.);
    let prompt = "Review the payment form";
    click(cx, "prompt-editor");
    cx.simulate_input(prompt);
    click(cx, "agent-minimize");
    assert!(cx.debug_bounds("prompt-editor").is_none());
    click(cx, "agent-restore");
    drag(cx, "agent-edge-top", 0., -120.);
    click(cx, "agent-open-tab");
    assert!(cx.debug_bounds("agent-tab").is_some());
    click(cx, "agent-dock");
    assert_text(cx, "prompt-editor", prompt);
    click(cx, "prompt-send");
    assert!(cx.debug_bounds("agent-working").is_some());
}

#[gpui::test]
fn agent_can_dock_on_untitled_and_empty_pages(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1300., 820.);
    click(cx, "new-tab");
    click(cx, "agent-open-tab");
    click(cx, "agent-dock");
    assert!(cx.debug_bounds("Untitled 1").is_some());
    for id in [
        "close-Untitled 1",
        "close-Receipt",
        "close-Checkout",
        "close-Payment form",
    ] {
        click(cx, id);
    }
    assert!(cx.debug_bounds("No open tabs").is_some());
    click(cx, "agent-open-tab");
    click(cx, "agent-dock");
    assert!(cx.debug_bounds("No open tabs").is_some());
    assert!(cx.debug_bounds("agent-popup").is_some());
}

fn drag(cx: &mut VisualTestContext, handle: &'static str, dx: f32, dy: f32) {
    let from = cx.debug_bounds(handle).expect(handle).center();
    let to = from + point(px(dx), px(dy));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

fn reset_popup(cx: &mut VisualTestContext) {
    let position = cx.debug_bounds("agent-resize-left").unwrap().center();
    cx.simulate_event(gpui::MouseDownEvent {
        position,
        button: MouseButton::Left,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn moved_popup_restores_from_the_document_corner_with_or_without_the_inspector(
    cx: &mut TestAppContext,
) {
    let cx = workspace(cx, 1400., 820.);
    let popup = cx.debug_bounds("agent-popup").unwrap();
    let inspector = cx.debug_bounds("pane-Right sidebar").unwrap();
    drag(cx, "agent-title-bar", 280., -180.);
    let moved = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(moved.origin, popup.origin + point(px(280.), px(-180.)));
    assert_eq!(moved.size, popup.size);
    assert!(inspector.contains(&cx.debug_bounds("agent-minimize").unwrap().center()));

    drag(cx, "agent-resize-bottom-right", 48., 64.);
    let larger = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(larger.origin, moved.origin);
    assert_eq!(larger.right(), moved.right() + px(48.));
    assert_eq!(larger.bottom(), moved.bottom() + px(64.));
    drag(cx, "agent-resize-bottom-left", -40., 64.);
    let resized = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(resized.left(), larger.left() - px(40.));
    assert_eq!(resized.bottom(), larger.bottom() + px(64.));
    assert_eq!(resized.top(), larger.top());
    assert_eq!(resized.right(), larger.right());

    click(cx, "agent-minimize");
    for open in [true, false] {
        assert_eq!(cx.debug_bounds("pane-Right sidebar").is_some(), open);
        let page = cx.debug_bounds("entity-Design/Payment form").unwrap();
        let icon = cx.debug_bounds("agent-restore").unwrap();
        assert_eq!(icon.size, size(px(32.), px(32.)));
        assert!((page.right() - icon.right() - px(12.)).abs() <= px(1.));
        assert_eq!(page.bottom() - icon.bottom(), px(12.));
        click(cx, "toggle-Right sidebar");
    }
    assert!(cx.debug_bounds("agent-resize-left").is_none());
    click(cx, "agent-restore");
    assert_eq!(cx.debug_bounds("agent-popup"), Some(resized));
    click(cx, "agent-open-tab");
    click(cx, "agent-dock");
    assert_eq!(cx.debug_bounds("agent-popup"), Some(resized));
    assert_eq!(cx.debug_bounds("pane-Right sidebar"), Some(inspector));
}

#[gpui::test]
fn dragging_either_top_corner_keeps_the_opposite_corner_fixed(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1400., 820.);
    let popup = cx.debug_bounds("agent-popup").unwrap();
    drag(cx, "agent-resize-left", -48., -160.);
    let resized = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(resized.left(), popup.left() - px(48.));
    assert_eq!(resized.right(), popup.right());
    assert_eq!(resized.top(), popup.top() - px(160.));
    assert_eq!(resized.bottom(), popup.bottom());

    drag(cx, "agent-resize-right", -64., 48.);
    let smaller = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(smaller.bottom_left(), resized.bottom_left());
    assert_eq!(smaller.right(), resized.right() - px(64.));
    assert_eq!(smaller.top(), resized.top() + px(48.));
    click(cx, "agent-open-tab");
    assert!(cx.debug_bounds("agent-resize-right").is_none());
    click(cx, "agent-dock");
    assert_eq!(cx.debug_bounds("agent-popup"), Some(smaller));

    reset_popup(cx);
    assert_eq!(cx.debug_bounds("agent-popup"), Some(popup));
}

#[gpui::test]
fn dragging_an_edge_moves_only_that_edge(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1400., 820.);
    drag(cx, "agent-title-bar", 0., -220.);
    let popup = cx.debug_bounds("agent-popup").unwrap();
    let mut expected = popup;
    for (edge, dx, dy) in [
        ("agent-edge-left", -52., 86.),
        ("agent-edge-top", 42., -54.),
        ("agent-edge-right", -48., -62.),
        ("agent-edge-bottom", 21., 60.),
    ] {
        drag(cx, edge, dx, dy);
        match edge {
            "agent-edge-left" => {
                expected.origin.x += px(dx);
                expected.size.width -= px(dx);
            }
            "agent-edge-top" => {
                expected.origin.y += px(dy);
                expected.size.height -= px(dy);
            }
            "agent-edge-right" => expected.size.width += px(dx),
            _ => expected.size.height += px(dy),
        }
        assert_eq!(cx.debug_bounds("agent-popup"), Some(expected), "{edge}");
    }
}

#[gpui::test]
fn narrowing_a_reply_keeps_its_top_and_bottom_edges_fixed(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1400., 820.);
    click(cx, "prompt-editor");
    cx.simulate_input("Summarize this screen");
    cx.simulate_keystrokes("enter");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(8));
    cx.run_until_parked();
    assert!(cx.debug_bounds("agent-copy-0").is_some());
    let initial = cx.debug_bounds("agent-popup").unwrap();
    drag(cx, "agent-edge-left", 200., 30.);
    let narrower = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(narrower.top(), initial.top());
    assert_eq!(narrower.bottom_right(), initial.bottom_right());
    assert_eq!(narrower.left(), initial.left() + px(200.));
}

#[gpui::test]
fn dragging_beyond_the_viewport_keeps_the_controls_reachable(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1400., 820.);
    drag(cx, "agent-title-bar", 2000., 2000.);
    let moved = cx.debug_bounds("agent-popup").unwrap();
    let inspector = cx.debug_bounds("pane-Right sidebar").unwrap();
    assert!((px(0.)..=px(24.)).contains(&(inspector.right() - moved.right())));
    assert!((px(0.)..=px(24.)).contains(&(inspector.bottom() - moved.bottom())));
    drag(cx, "agent-resize-left", -2000., -2000.);
    for (width, height) in [(1400., 820.), (820., 560.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.run_until_parked();
        let popup = cx.debug_bounds("agent-popup").unwrap();
        let left = cx.debug_bounds("pane-Left sidebar").unwrap();
        let right = cx.debug_bounds("pane-Right sidebar").unwrap();
        assert!(popup.left() >= left.left() && popup.left() < left.right());
        assert!(popup.right() <= right.right() && popup.right() > right.left());
        assert!(popup.top() >= left.top() && popup.bottom() <= left.bottom());
    }
    drag(cx, "agent-resize-right", -2000., 2000.);
    let popup = cx.debug_bounds("agent-popup").unwrap();
    assert_eq!(popup.size.width, px(260.));
    for id in [
        "prompt-send",
        "prompt-editor",
        "agent-open-tab",
        "agent-minimize",
    ] {
        assert!(
            popup.contains(&cx.debug_bounds(id).unwrap().center()),
            "{id}"
        );
    }
}

#[gpui::test]
fn resized_composer_accommodates_multiline_drafts(cx: &mut TestAppContext) {
    let cx = workspace(cx, 1200., 720.);
    drag(cx, "agent-resize-left", 180., 10.);
    click(cx, "prompt-editor");
    cx.simulate_input("Review");
    for _ in 0..5 {
        cx.simulate_keystrokes("shift-enter");
        cx.simulate_input("the payment form");
    }
    let popup = cx.debug_bounds("agent-popup").unwrap();
    let send = cx.debug_bounds("prompt-send").unwrap();
    assert!(
        send.bottom() <= popup.bottom(),
        "{send:?} outside {popup:?}"
    );
    click(cx, "prompt-send");
    assert!(cx.debug_bounds("agent-working").is_some());
}

#[gpui::test]
fn the_end_of_the_document_scrolls_above_a_resized_chat(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent};
    let cx = workspace(cx, 1190., 700.);
    drag(cx, "agent-resize-left", 0., -224.);
    let popup = cx.debug_bounds("agent-popup").unwrap();
    let position = point(popup.center().x, popup.top() - px(36.));
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-1500.))),
        ..Default::default()
    });
    cx.run_until_parked();
    let end = cx.debug_bounds("child-table-Design rules").unwrap();
    assert!(
        end.bottom() <= popup.top(),
        "last table {end:?} under chat {popup:?}"
    );
}
