use components::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, MenuItem, Theme, UiText,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Dropdown menu",
    Icon::ChevronDown,
    "Choose an action or change a notification preference.",
    render,
)
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Watching", false),
])
.cases(&["Actions", "Submenus"]);

pub(super) fn with_status(
    menu: impl IntoElement,
    message: impl Into<gpui::SharedString>,
    theme: Theme,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .ui_text()
        .child(menu)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .meta_text()
                .text_color(theme.muted_foreground)
                .child(message.into()),
        )
        .into_any_element()
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let watching = gallery.story.enabled("Watching");
    let filter = gallery.story.value("Filter");
    let menus = gallery.story.case == 1;
    let actions = [
        "Draft ready",
        "Opened draft",
        "Duplicated draft",
        "All changes",
        "My changes",
        "Draft removed",
    ];
    let trigger = Button::new("change-actions", "Change actions")
        .popup_trigger()
        .variant(ButtonVariant::Outline)
        .render(t)
        .debug_selector(|| "dropdown-trigger".into());
    let mut items = vec![
        MenuItem::new(1, "Open draft"),
        MenuItem::new(2, "Duplicate"),
        MenuItem::separator(),
    ];
    if menus {
        items.push(MenuItem::submenu(
            "Show",
            [
                MenuItem::new(3, "All changes").radio(filter == 0),
                MenuItem::new(4, "My changes").radio(filter == 1),
            ],
        ));
        items.push(MenuItem::new(5, "Remove draft").destructive(true));
    } else {
        items.push(MenuItem::new(0, "Watch updates").checked(watching));
    }
    let menu = DropdownMenu::new("actions", trigger, items)
        .size([DropdownMenuSize::Default, DropdownMenuSize::Small][gallery.story.value("Size")])
        .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
            if *index == 0 {
                gallery.story.set("Watching", usize::from(!watching));
                gallery.story.log(if watching {
                    "Muted updates"
                } else {
                    "Watching updates"
                });
            } else {
                if matches!(*index, 3 | 4) {
                    gallery.story.set("Filter", *index - 3);
                }
                gallery.story.set("Action", *index);
                gallery.story.log(actions[*index]);
            }
            cx.notify();
        }))
        .render(t, window, cx);
    let mut status = format!("{}.", actions[gallery.story.value("Action")]);
    if !menus {
        status.push_str(if watching {
            " Watching updates."
        } else {
            " Updates muted."
        });
    }
    with_status(menu, status, t)
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn menu_matches_the_trigger_width_and_spacing(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn submenu_selection_updates_the_radio_group_until_dismissed(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 1);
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn checkboxes_keep_the_menu_open_and_actions_close_it(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn keyboard_scrolls_to_an_offscreen_submenu(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, px, size};
    struct LongMenu(Theme);
    impl Render for LongMenu {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let trigger = Button::new("trigger", "Actions")
                .popup_trigger()
                .render(self.0)
                .debug_selector(|| "trigger".into());
            let mut rows = (0..12)
                .map(|i| MenuItem::new(i, format!("Action {i}")))
                .collect::<Vec<_>>();
            rows.push(MenuItem::submenu(
                "Show",
                [MenuItem::new(12, "All changes")],
            ));
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(DropdownMenu::new("actions", trigger, rows).render(self.0, w, cx))
        }
    }

    for theme in [Theme::light(), Theme::dark()] {
        let (_, cx) = cx.add_window_view(|_, _| LongMenu(theme));
        cx.simulate_resize(size(px(820.), px(320.)));
        cx.run_until_parked();
        let trigger = cx.debug_bounds("trigger").unwrap();
        cx.simulate_click(trigger.center(), Modifiers::none());
        cx.simulate_keystrokes("end");
        let popup = cx.debug_bounds("menu-0").unwrap();
        let row = cx.debug_bounds("menu-0-row-12").unwrap();
        assert_eq!(popup.top(), trigger.bottom() + px(4.));
        assert!(row.bottom() <= popup.bottom());
        cx.simulate_keystrokes("right");
        let child = cx.debug_bounds("menu-1").unwrap();
        assert!(child.top() <= row.center().y && child.bottom() >= row.center().y);
        cx.simulate_keystrokes("left home");
        assert!(cx.debug_bounds("menu-0-row-0").unwrap().top() >= popup.top());
    }
}
