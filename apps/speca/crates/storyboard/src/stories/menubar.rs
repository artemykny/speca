use components::{Icon, MenuItem, Menubar};
use gpui::{AnyElement, Context, Window};

use super::dropdown_menu::with_status;
use crate::{Gallery, catalog::Story};

pub(super) const STORY: Story = Story::component(
    "Menubar",
    Icon::More,
    "Use the arrow keys to move between menus and actions.",
    render,
);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let actions = [
        "Choose an action.",
        "New draft created",
        "Draft opened",
        "Last edit undone",
        "Last edit restored",
    ];
    let menu = Menubar::new(
        "editing",
        [
            MenuItem::submenu(
                "File",
                [
                    MenuItem::new(1, "New draft"),
                    MenuItem::new(2, "Open draft"),
                    MenuItem::separator(),
                    MenuItem::new(0, "Export").disabled(true),
                ],
            ),
            MenuItem::submenu("Edit", [MenuItem::new(3, "Undo"), MenuItem::new(4, "Redo")]),
        ],
    )
    .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
        gallery.story.set("Action", *index);
        gallery.story.log(actions[*index]);
        cx.notify();
    }))
    .render(gallery.theme, window, cx);
    with_status(menu, actions[gallery.story.value("Action")], gallery.theme)
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn pressing_a_trigger_opens_the_menu_before_release(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("menu-trigger-0").unwrap().center();
    cx.simulate_mouse_down(first, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_some());
    cx.simulate_mouse_up(first, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_some());
    cx.simulate_click(first, gpui::Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_none());
}
