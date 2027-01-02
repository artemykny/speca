use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, point, px, size};

#[gpui::test]
fn select_parent_in_window_layout_without_switching_tabs(cx: &mut TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, "Window layout");
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.run_until_parked();
    let select = cx.debug_bounds("Select").unwrap();
    let position = cx.debug_bounds("tab-Checkout").unwrap().center();
    cx.simulate_click(select.center(), Modifiers::none());
    cx.simulate_mouse_move(position, None, Modifiers::none());
    let child = cx.debug_bounds("component-info").unwrap();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(36.))),
        ..Default::default()
    });
    let parent = cx.debug_bounds("component-info").unwrap();
    assert!(parent.size.height > child.size.height);
    cx.simulate_click(position, Modifiers::none());
    let path = cx.read_from_clipboard().unwrap().text().unwrap();
    assert!(path.starts_with(
            "Views / Window / Window layout / Sidebars open / Composed / left-split / right-split / documents / tab-1 / Checkout\napps/speca/crates/components/src/controls/tabs.rs:"
        ), "{path}");
    assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
}

#[gpui::test]
fn inspect_the_selected_structure_slot(cx: &mut TestAppContext) {
    use crate::tests::{click, focus_story};

    let (_, cx) = focus_story(cx, "Window layout");
    cx.simulate_resize(size(px(1160.), px(780.)));
    click(cx, "toggle-Structure");
    let position = cx.debug_bounds("slot-Document").unwrap().center();
    click(cx, "Select");
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_click(position, Modifiers::none());
    let path = cx.read_from_clipboard().unwrap().text().unwrap();
    assert!(
        path.starts_with("Views / Window / Window layout / Sidebars open / Structure / "),
        "{path}"
    );
    assert!(path.lines().next().unwrap().contains("Document"), "{path}");
}

#[gpui::test]
fn inspect_button_without_activating_or_moving_it(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Button");
    let select = cx.debug_bounds("Select").unwrap();
    let button = cx.debug_bounds("example-button-0").unwrap();
    cx.simulate_click(select.center(), Modifiers::none());
    assert_eq!(cx.debug_bounds("example-button-0").unwrap(), button);
    cx.simulate_mouse_move(button.center(), None, Modifiers::none());
    assert!(cx.debug_bounds("component-info").is_some());
    cx.simulate_click(button.center(), Modifiers::none());
    let path = cx.read_from_clipboard().unwrap().text().unwrap();
    assert!(
        path.contains("Components / Button / Playground / example-0"),
        "{path}"
    );
    assert!(
        path.contains("apps/speca/crates/components/src/controls/button.rs:"),
        "{path}"
    );
    gallery.read_with(cx, |g, _| {
        assert!(g.story.actions.is_empty());
    });
    assert!(cx.debug_bounds("copied-path").is_some());
    assert!(cx.debug_bounds("Compare").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("copied-path").is_none());
    cx.simulate_click(button.center(), Modifiers::none());
    gallery.read_with(cx, |g, _| {
        assert!(g.expanded);
        assert_eq!(g.story.actions.len(), 1);
    });
}
