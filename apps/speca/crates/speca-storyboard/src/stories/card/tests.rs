use super::STORY;
use crate::{Gallery, tests::click};
use gpui::{Modifiers, TestAppContext, point, px, size};

#[gpui::test]
fn the_inspector_edits_and_replaces_the_action_in_place(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |g, cx| g.set_story(&STORY, 0, cx));
    cx.simulate_resize(size(px(1160.), px(900.)));
    cx.run_until_parked();

    let label = "control-Action/Badge/Label";
    click(cx, label);
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Published");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.text("Action/Badge/Label"), "Published")
    });

    let tabs = cx.debug_bounds("control-Action").unwrap();
    let choose = |cx: &mut gpui::VisualTestContext, x| {
        cx.simulate_click(point(x, tabs.center().y), Modifiers::none());
    };
    choose(cx, tabs.right() - px(16.));
    gallery.read_with(cx, |g, _| assert_eq!(g.text("Action"), "None"));
    assert!(cx.debug_bounds(label).is_none());
    choose(cx, tabs.left() + tabs.size.width * 0.39);
    assert!(cx.debug_bounds("control-Action/Button/Size").is_some());
    let button = "example-button-0";
    let size = cx.debug_bounds(button).unwrap().size;
    let sizes = cx.debug_bounds("control-Action/Button/Size").unwrap();
    cx.simulate_click(
        point(sizes.right() - px(16.), sizes.center().y),
        Modifiers::none(),
    );
    assert!(cx.debug_bounds(button).unwrap().size.height > size.height);
    click(cx, button);
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions[0], "Action / Button / on_click")
    });

    choose(cx, tabs.left() + px(16.));
    assert!(cx.debug_bounds(button).is_none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.text("Action/Badge/Label"), "Published")
    });
    click(cx, "reset-preview");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.text("Action/Badge/Label"), "Draft");
        assert_eq!(g.text("Action/Badge/Variant"), "Secondary");
        assert!(g.story.actions.is_empty());
    });
}

#[gpui::test]
fn grandchild_callbacks_only_change_their_own_slot(cx: &mut TestAppContext) {
    let (gallery, cx) = crate::tests::open_case(cx, STORY.name, None);
    gallery.update(cx, |g, cx| {
        assert!(g.story.set_property("Content", "Item".into()));
        assert!(g.story.set_property("Content/Item/Action", "Toggle".into()));
        assert!(g.story.set_property("Footer", "Toggle".into()));
        assert!(g.story.set_property("Footer/Toggle/Disabled", true.into()));
        assert!(!g.story.set_property("Action", "Missing".into()));
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "slot-Footer/Toggle");
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    click(cx, "slot-Content/Item/Action/Toggle");
    gallery.read_with(cx, |g, _| {
        assert_eq!(
            g.story.property("Content/Item/Action/Toggle/Pressed"),
            Some(true.into())
        );
        assert_eq!(
            g.story.property("Footer/Toggle/Pressed"),
            Some(false.into())
        );
        assert_eq!(
            g.story.property("Footer/Toggle/Disabled"),
            Some(true.into())
        );
        assert!(g.story.actions[0].starts_with("Content / Item / Action / Toggle / on_click"));
    });
}
