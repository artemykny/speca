use components::{ContextMenu, Icon, MenuItem};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

use super::dropdown_menu::with_status;
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Context menu",
    Icon::Button,
    "Open actions at the pointer or from the keyboard.",
    render,
)
.controls(&[Control::Toggle("Allow delete", false)]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let actions = ["No action selected.", "Opened", "Duplicated", "Deleted"];
    let target = div()
        .id("target")
        .debug_selector(|| "context-target".into())
        .role(Role::Button)
        .tab_index(0)
        .aria_label("Open context menu")
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .h(px(160.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(components::Theme::RADIUS_LG))
        .border_1()
        .border_dashed()
        .border_color(t.border)
        .focus_visible(|mut s| {
            s.border_style = Some(gpui::BorderStyle::Solid);
            s.border_2().border_color(t.ring.opacity(0.5))
        })
        .child("Right-click or press Shift+F10");
    let menu = ContextMenu::new(
        "context",
        target,
        [
            MenuItem::new(1, "Open"),
            MenuItem::new(2, "Duplicate"),
            MenuItem::separator(),
            MenuItem::new(3, "Delete")
                .destructive(gallery.story.enabled("Allow delete"))
                .disabled(!gallery.story.enabled("Allow delete")),
        ],
    )
    .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
        gallery.story.set("Action", *index);
        gallery.story.log(actions[*index]);
        cx.notify();
    }))
    .render(t, window, cx);
    with_status(menu, actions[gallery.story.value("Action")], t)
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn context_menu_anchors_at_pointer_and_skips_disabled_delete(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    let target = cx.debug_bounds("context-target").unwrap().center();
    cx.simulate_mouse_down(target, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(target, MouseButton::Right, Modifiers::none());
    let menu = cx.debug_bounds("menu-0").unwrap();
    assert_eq!(menu.size, gpui::size(px(144.), px(101.)));
    assert!((menu.left() - target.x).abs() <= px(0.5));
    assert!((menu.top() - target.y - px(4.)).abs() <= px(0.5));
    cx.simulate_keystrokes("end enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Action")), 2);
    assert!(cx.debug_bounds("menu-0").is_none());
    cx.simulate_keystrokes("shift-f10 enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Action")), 1);
}
