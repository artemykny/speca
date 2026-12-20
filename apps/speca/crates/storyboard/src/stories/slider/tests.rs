use gpui::px;

#[gpui::test]
fn keyboard_focus_ring_follows_the_slider_thumb(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Slider");
    let track = cx
        .debug_bounds("preview-scale")
        .unwrap()
        .scale(cx.update(|window, _| window.scale_factor()));
    let color = gallery.read_with(cx, |g, _| g.theme.ring.opacity(0.3));
    let ring = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, _| {
            window
                .painted_quads()
                .into_iter()
                .find(|quad| quad.border_color == color)
                .map(|quad| quad.bounds.center())
        })
    };
    assert_eq!(ring(cx), Some(track.center()));
    cx.simulate_keystrokes("right");
    assert!(ring(cx).unwrap().x > track.center().x);
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(ring(cx), None);
}

#[gpui::test]
fn clicking_the_track_focuses_the_thumb_for_keyboard_adjustments(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Slider");
    let track = cx.debug_bounds("preview-scale").unwrap();
    let position = gpui::point(track.left() + px(8.), track.center().y);
    cx.simulate_click(position, gpui::Modifiers::none());
    cx.simulate_keystrokes("right pageup");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "70%");
    });
}

#[gpui::test]
fn grabbing_a_thumb_does_not_change_its_value(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = crate::tests::focus_story(cx, "Slider");
    let track = cx.debug_bounds("preview-scale").unwrap();
    let grab = track.center() + point(px(6.), px(4.));
    cx.simulate_mouse_down(grab, MouseButton::Left, Modifiers::none());
    // A half step spans 18.4px. Moving 16px should still be below that
    // threshold even though the pointer is now 22px from the original centre.
    let near = grab + point(px(16.), px(0.));
    cx.simulate_mouse_move(near, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    let far = grab + point(px(20.), px(0.));
    cx.simulate_mouse_move(far, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(far, MouseButton::Left, Modifiers::none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "110%");
    });
}

#[gpui::test]
fn track_ties_select_the_upper_thumb_and_collapsed_ranges_can_reopen(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{Modifiers, MouseButton, point};
    let (gallery, cx) = crate::tests::focus_story(cx, "Slider");
    gallery.update(cx, |g, cx| {
        g.story.set("Range", 1);
        cx.notify();
    });
    cx.run_until_parked();
    let track = cx.debug_bounds("preview-scale").unwrap();
    let at = |fraction| {
        point(
            track.left() + px(8.) + (track.size.width - px(16.)) * fraction,
            track.center().y,
        )
    };
    cx.simulate_click(at(0.75), Modifiers::none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "100% – 130%")
    });
    cx.simulate_keystrokes("home left");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "100% – 100%")
    });
    for (from, to, expected) in [
        (0.5, 0., "50% – 50%"),
        (0., 0.5, "50% – 100%"),
        (0., 1., "150% – 150%"),
        (1., 0.5, "100% – 150%"),
    ] {
        cx.simulate_mouse_down(at(from), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(at(to), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at(to), MouseButton::Left, Modifiers::none());
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.actions.front().unwrap(), expected)
        });
    }
}
