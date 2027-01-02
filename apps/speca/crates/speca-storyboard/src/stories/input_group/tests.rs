use gpui::px;

#[gpui::test]
fn inline_action_keeps_its_edits_when_switching_components(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::open_case(cx, "Input group", None);
    cx.simulate_resize(gpui::size(px(1160.), px(900.)));
    cx.run_until_parked();
    let button = cx.debug_bounds("example-button-0").unwrap();
    let group = cx.debug_bounds("search-group").unwrap();
    assert!(group.contains(&button.center()));
    assert!(button.size.height < group.size.height);
    gallery.update(cx, |g, cx| {
        let label = "Inline end/Button/Label";
        assert_eq!(g.story.property(label), Some("Search".into()));
        assert!(g.story.set_property(label, "Search changes".into()));
        cx.notify();
    });
    cx.run_until_parked();
    let edited = cx.debug_bounds("example-button-0").unwrap();
    assert!(edited.size.width > button.size.width);
    assert_eq!(edited.right(), button.right());
    for component in ["Badge", "None", "Button"] {
        gallery.update(cx, |g, cx| {
            assert!(g.story.set_property("Inline end", component.into()));
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(
            cx.debug_bounds("example-button-0").map(|b| b.size),
            (component == "Button").then_some(edited.size)
        );
    }
    crate::tests::click(cx, "example-button-0");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions[0], "Inline end / Button / on_click");
    });
}

#[gpui::test]
fn clicking_the_search_icon_focuses_the_editor(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input group");
    let group = cx.debug_bounds("search-group").unwrap();
    let icon = gpui::point(group.left() + px(17.), group.center().y);
    cx.simulate_click(icon, gpui::Modifiers::none());
    cx.simulate_input("Draft");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Submitted “Draft”");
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
