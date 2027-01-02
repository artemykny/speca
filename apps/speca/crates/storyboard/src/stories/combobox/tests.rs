use super::STORY;
use crate::Gallery;
use gpui::px;

#[gpui::test]
fn compact_combobox_keeps_its_height_after_selection(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    for (case, selector) in [(0, "picker-option-0"), (2, "picker-option-1")] {
        gallery.update(cx, |g, cx| {
            g.story = crate::catalog::StoryState::new(&STORY, case);
            g.story.set("Small", 1);
            cx.notify();
        });
        cx.run_until_parked();
        let before = cx.debug_bounds("status-combobox").unwrap();
        let toggle = cx.debug_bounds("combobox-toggle").unwrap();
        assert_eq!(before.size.height, px(28.));
        cx.simulate_click(before.center(), gpui::Modifiers::none());
        let option = cx.debug_bounds(selector).unwrap();
        assert_eq!(option.size.height, px(24.));
        cx.simulate_click(option.center(), gpui::Modifiers::none());
        assert_eq!(cx.debug_bounds("status-combobox"), Some(before));
        assert_eq!(cx.debug_bounds("combobox-toggle"), Some(toggle));
    }
}

#[gpui::test]
fn hover_select_and_clear_preserve_the_popup_state(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery
    });
    cx.run_until_parked();
    let toggle = cx.debug_bounds("combobox-toggle").unwrap().center();
    let mods = gpui::Modifiers::none();
    cx.simulate_click(toggle, mods);
    let popup = cx.debug_bounds("picker-popup").unwrap();
    let first = gpui::point(popup.center().x, popup.top() + px(16.));
    cx.simulate_mouse_move(first, None, mods);
    cx.simulate_keystrokes("down enter");
    assert!(cx.debug_bounds("picker-popup").is_none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Selected In review")
    });
    cx.simulate_click(toggle, mods);
    assert!(cx.debug_bounds("picker-popup").is_none());
    cx.simulate_click(toggle, mods);
    cx.simulate_click(popup.center(), mods);
    cx.simulate_click(toggle - gpui::point(px(80.), px(0.)), mods);
    cx.simulate_click(toggle, mods);
    assert!(cx.debug_bounds("picker-popup").is_some());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Cleared statuses")
    });
}
