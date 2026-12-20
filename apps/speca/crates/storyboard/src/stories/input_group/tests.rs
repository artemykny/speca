use gpui::px;

#[gpui::test]
fn clicking_the_search_icon_focuses_the_editor(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input group");
    let group = cx.debug_bounds("search-group").unwrap();
    let icon = gpui::point(group.left() + px(17.), group.center().y);
    cx.simulate_click(icon, gpui::Modifiers::none());
    cx.simulate_input("Draft");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Searching for “Draft”.");
    });
}

#[gpui::test]
fn input_group_follows_the_editor_size(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input group");
    gallery.update(cx, |g, cx| {
        g.story.set("Size", 1);
        cx.notify();
    });
    cx.run_until_parked();
    let group = cx.debug_bounds("search-group").unwrap();
    assert_eq!(
        group.size.height,
        px(components::Theme::SMALL_CONTROL_HEIGHT)
    );
}
