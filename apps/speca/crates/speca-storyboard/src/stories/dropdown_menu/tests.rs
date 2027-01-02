use super::STORY;
use crate::{Gallery, StoryState};

#[gpui::test]
fn menu_matches_the_trigger_width_and_spacing(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("dropdown-trigger").unwrap();
    cx.simulate_mouse_down(
        trigger.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    cx.run_until_parked();
    assert!(cx.debug_bounds("menu-0").is_some());
    cx.simulate_mouse_up(
        trigger.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    let menu = cx.debug_bounds("menu-0").unwrap();
    // GPUI rounds the anchor offset to a whole logical pixel.
    assert!((menu.left() - trigger.left()).abs() <= gpui::px(0.5));
    assert!((menu.top() - trigger.bottom() - gpui::px(4.)).abs() <= gpui::px(0.5));
    assert_eq!(menu.size.width, trigger.size.width.max(gpui::px(128.)));
    assert_eq!(
        cx.debug_bounds("menu-0-row-0").unwrap().size.height,
        gpui::px(28.)
    );
    assert_eq!(menu.size.height, gpui::px(101.));
}

#[gpui::test]
fn submenu_selection_updates_the_radio_group_until_dismissed(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = StoryState::new(&STORY, 1);
        gallery.story.set("Pin open", 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("dropdown-trigger").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.simulate_keystrokes("down down down right");
    cx.simulate_keystrokes("left");
    assert!(cx.debug_bounds("menu-1").is_none());
    cx.simulate_keystrokes("right");
    let submenu = cx.debug_bounds("menu-1").unwrap();
    let menu = cx.debug_bounds("menu-0").unwrap();
    assert!(submenu.left() >= menu.right() - gpui::px(4.));
    cx.simulate_keystrokes("down enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Filter")), 1);
    assert!(cx.debug_bounds("menu-1").is_some());
    cx.simulate_keystrokes("escape escape");
    assert!(cx.debug_bounds("menu-0").is_none());
}

#[gpui::test]
fn checkboxes_keep_the_menu_open_and_actions_close_it(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 0);
        gallery.story.set("Pin open", 0);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("dropdown-trigger").unwrap();
    let mods = gpui::Modifiers::none();
    cx.simulate_click(trigger.center(), mods);
    let popup = cx.debug_bounds("menu-0").unwrap();
    cx.simulate_click(
        gpui::point(popup.center().x, popup.bottom() - gpui::px(20.)),
        mods,
    );
    assert!(gallery.read_with(cx, |g, _| g.story.enabled("Watching")));
    assert!(cx.debug_bounds("menu-0").is_some());
    cx.simulate_keystrokes("d enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Action")), 2);
    assert!(cx.debug_bounds("menu-0").is_none());
}

#[gpui::test]
fn menus_and_submenus_are_visible_without_a_trigger(cx: &mut gpui::TestAppContext) {
    use crate::stories::{context_menu, menubar, navigation_menu};
    use gpui::px;

    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (story, case) in [
        (&STORY, 0),
        (&STORY, 1),
        (&context_menu::STORY, 0),
        (&menubar::STORY, 0),
        (&navigation_menu::STORY, 0),
    ] {
        gallery.update(cx, |g, cx| {
            g.story = StoryState::new(story, case);
            cx.notify();
        });
        cx.run_until_parked();
        let popup = cx.debug_bounds("menu-0").expect(story.name);
        assert!(popup.size.height > px(80.));
        if story.name == STORY.name {
            let trigger = cx.debug_bounds("dropdown-trigger").unwrap();
            assert_eq!(popup.size.width, trigger.size.width.max(px(128.)));
            assert_eq!(popup.top(), trigger.bottom() + px(4.));
            assert_eq!(popup.left(), trigger.left());
        }
        if case == 1 {
            let submenu = cx.debug_bounds("menu-1").unwrap();
            let row = cx.debug_bounds("menu-0-row-3").unwrap();
            assert!(submenu.left() >= row.right() - px(4.));
            assert!(
                (submenu.top() - row.top()).abs() <= px(4.),
                "{submenu:?} {row:?}"
            );
        }
        cx.update(|window, cx| {
            assert!(gpui::Focusable::focus_handle(gallery.read(cx), cx).is_focused(window))
        });
    }
}
