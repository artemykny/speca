use super::STORY;
use crate::Gallery;

#[gpui::test]
fn hover_opens_the_workspace_and_click_selects_a_link(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("menu-trigger-0").unwrap();
    cx.simulate_mouse_move(trigger.center(), None, gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    let links = cx.debug_bounds("menu-0").unwrap();
    assert_eq!(links.top(), trigger.bottom() + gpui::px(8.));
    assert_eq!(links.size, gpui::size(gpui::px(192.), gpui::px(92.)));
    cx.simulate_mouse_move(links.center(), None, gpui::Modifiers::none());
    cx.simulate_click(links.center(), gpui::Modifiers::none());
    assert_eq!(
        gallery.read_with(cx, |gallery, _| gallery.story.value("Page")),
        1
    );
    assert!(cx.debug_bounds("menu-0").is_none());
}

#[gpui::test]
fn tab_moves_through_the_open_workspace_links(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("menu-trigger-0").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.simulate_keystrokes("tab tab enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Page")), 1);
}
