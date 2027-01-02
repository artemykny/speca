#[gpui::test]
fn joined_buttons_fill_the_group_across_both_orientations(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Button group");
    let size = gpui::px(components::Theme::CONTROL_HEIGHT);
    let group = cx.debug_bounds("zoom-group").unwrap();
    assert_eq!(group.size.height, size);
    assert_eq!(
        cx.debug_bounds("zoom-out").unwrap().size,
        gpui::size(size, size)
    );
    gallery.update(cx, |g, cx| {
        g.story.set("Vertical", 1);
        cx.notify();
    });
    cx.run_until_parked();
    let group = cx.debug_bounds("zoom-group").unwrap();
    let button = cx.debug_bounds("zoom-out").unwrap();
    assert_eq!(button.size, gpui::size(group.size.width, size));
    assert_eq!(group.size.height, size * 3.);
}
