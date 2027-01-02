use super::STORY;
#[cfg(debug_assertions)]
use gpui::px;

#[cfg(debug_assertions)]
#[gpui::test]
fn document_close_affordances_keep_the_preview_intact(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::open_case(cx, STORY.name, Some("Documents"));
    cx.simulate_resize(gpui::size(px(1160.), px(780.)));
    cx.run_until_parked();
    for target in ["tab-Orders", "close-Cart", "close-Orders", "close-Checkout"] {
        let center = cx.debug_bounds(target).unwrap().center();
        cx.simulate_click(center, gpui::Modifiers::none());
        assert_eq!(
            gallery.read_with(cx, |g, _| g.story.value("Selected tab")),
            2
        );
    }
    assert!(cx.debug_bounds("tab-Checkout").is_some());
}

#[cfg(debug_assertions)]
#[gpui::test]
fn arrow_keys_move_focus_without_changing_the_selected_tab(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::open_case(cx, STORY.name, None);
    cx.run_until_parked();
    let first = cx.debug_bounds("tab-0").unwrap();
    assert_eq!(
        first.size.height,
        px(components::Theme::SMALL_CONTROL_HEIGHT)
    );
    cx.simulate_click(first.center(), gpui::Modifiers::none());
    cx.simulate_keystrokes("left");
    assert_eq!(
        gallery.read_with(cx, |g, _| g.story.value("Selected tab")),
        0
    );
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert_eq!(
        gallery.read_with(cx, |g, _| g.story.value("Selected tab")),
        2
    );
}

#[gpui::test]
fn shift_tab_leaves_the_tab_list_after_an_arrow_key(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    let selected = cx.update(|window, cx| window.focused(cx).unwrap());
    cx.simulate_keystrokes("right shift-tab");
    assert!(!cx.update(|window, _| selected.is_focused(window)));
    cx.simulate_keystrokes("tab");
    assert!(cx.update(|window, _| selected.is_focused(window)));
}
