use super::STORY;
#[cfg(debug_assertions)]
use gpui::px;

#[gpui::test]
fn arrows_stop_at_the_ends_of_the_list(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_keystrokes("down end down enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), 2);
    cx.simulate_keystrokes("down home up enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), 0);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn popup_keeps_the_trigger_visible_and_insets_every_option(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, size};
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    for (height, small, above) in [(780., 0, false), (200., 1, true)] {
        let row_height = if small == 1 { 24. } else { 28. };
        cx.simulate_resize(size(px(820.), px(height)));
        gallery.update(cx, |g, cx| {
            g.story.set("Small", small);
            cx.notify();
        });
        cx.run_until_parked();
        for (index, selector) in ["picker-option-0", "picker-option-1", "picker-option-2"]
            .into_iter()
            .enumerate()
        {
            let trigger = cx.debug_bounds("status-select").unwrap();
            assert_eq!(trigger.size.height, px(if small == 1 { 28. } else { 32. }));
            cx.simulate_click(trigger.center(), Modifiers::none());
            let popup = cx.debug_bounds("picker-popup").unwrap();
            assert_eq!(popup.left(), trigger.left());
            assert_eq!(
                popup.size,
                size(trigger.size.width, px(8. + 3. * row_height))
            );
            if above {
                assert_eq!(popup.bottom(), trigger.top() - px(4.));
            } else {
                assert_eq!(popup.top(), trigger.bottom() + px(4.));
            }
            let option = cx.debug_bounds(selector).unwrap();
            assert_eq!(option.left(), popup.left() + px(4.));
            assert_eq!(option.right(), popup.right() - px(4.));
            assert_eq!(
                option.top(),
                popup.top() + px(4. + index as f32 * row_height)
            );
            assert_eq!(option.size.height, px(row_height));
            cx.simulate_click(option.center(), Modifiers::none());
            assert!(cx.debug_bounds("picker-popup").is_none());
            assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), index);
        }
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn popup_follows_its_trigger_when_the_window_shrinks(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_keystrokes("down");
    cx.simulate_resize(gpui::size(px(740.), px(220.)));
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    let trigger = cx.debug_bounds("status-select").unwrap();
    let popup = cx.debug_bounds("picker-popup").unwrap();
    assert_eq!(popup.left(), trigger.left());
    assert_eq!(popup.bottom(), trigger.top() - px(4.));
}

#[cfg(debug_assertions)]
#[gpui::test]
fn pinning_exposes_each_list_without_focusing_it(cx: &mut gpui::TestAppContext) {
    use crate::{
        Gallery, StoryState,
        stories::{combobox, native_select},
    };
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (story, case) in [
        (&STORY, 0),
        (&native_select::STORY, 0),
        (&combobox::STORY, 3),
    ] {
        gallery.update(cx, |g, cx| {
            g.story = StoryState::new(story, case);
            if case == 0 {
                g.story.set("Pin open", 1);
            }
            cx.notify();
        });
        cx.run_until_parked();
        let popup = cx.debug_bounds("picker-popup").expect(story.name);
        let stage = cx.debug_bounds("story-stage").unwrap();
        assert!(popup.size.height > px(80.));
        assert!(stage.contains(&popup.center()));
        cx.update(|window, cx| {
            assert!(gpui::Focusable::focus_handle(gallery.read(cx), cx).is_focused(window))
        });
    }
}
