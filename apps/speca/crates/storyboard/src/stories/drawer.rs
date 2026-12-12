use components::{ButtonVariant, Drawer, Icon};
use gpui::{AnyElement, Context, Window, prelude::*};

use super::{
    dialog::trigger,
    sheet::{SIDES, details, side},
};
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Drawer",
    Icon::Layers,
    "Open a panel and drag its handle toward the edge to dismiss it.",
    render,
)
.controls(&[
    Control::Choice("Side", SIDES, 2),
    Control::Toggle("Swipe handle", false),
    Control::Toggle("Modal", true),
    Control::Toggle("Snap points", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    trigger(gallery, cx, "Open drawer", ButtonVariant::Outline)
        .when(gallery.story.enabled("Open"), |s| {
            let mut drawer = Drawer::new(details(cx))
                .side(side(gallery))
                .modal(gallery.story.enabled("Modal"))
                .swipe_handle(gallery.story.enabled("Swipe handle"));
            if gallery.story.enabled("Snap points") {
                drawer = drawer.snap_points([0.45, 0.8]);
            }
            s.child(drawer.render(gallery.theme, window, cx))
        })
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn dragging_the_handle_expands_collapses_and_dismisses(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, MouseButton, point, px};

    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.story.set("Snap points", 1);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("dialog-trigger").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let first = cx.debug_bounds("drawer-grip").unwrap();
    let swipe = |cx: &mut gpui::VisualTestContext, dy: f32| {
        let start = cx.debug_bounds("drawer-grip").unwrap().center();
        let end = start + point(px(0.), px(dy));
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    };
    swipe(cx, -100.);
    assert!(cx.debug_bounds("drawer-grip").unwrap().top() < first.top());
    swipe(cx, 100.);
    assert_eq!(cx.debug_bounds("drawer-grip").unwrap(), first);
    swipe(cx, 100.);
    assert!(!gallery.read_with(cx, |gallery, _| gallery.story.enabled("Open")));
}
