use components::{Button, ButtonVariant, Icon, Placement, Tooltip};
use gpui::{AnyElement, Context, Window, prelude::*};

use super::sheet::{SIDES, side};
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Tooltip",
    Icon::Info,
    "Hover over the button or focus it to see the hint.",
    render,
)
.controls(&[Control::Choice("Side", SIDES, 0)]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let button = Button::new("save", "Save")
        .variant(ButtonVariant::Outline)
        .on_click(cx.listener(|gallery, _, _, cx| {
            gallery.story.log("Saved changes");
            cx.notify();
        }))
        .render(gallery.theme)
        .debug_selector(|| "tooltip-trigger".into());
    Tooltip::new("hint", button, "Save your changes")
        .placement(Placement::new(side(gallery)))
        .render(gallery.theme, window, cx)
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn clicking_a_hovered_trigger_hides_the_tooltip_and_runs_the_action(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery
    });
    cx.run_until_parked();
    let center = cx.debug_bounds("tooltip-trigger").unwrap().center();
    cx.simulate_mouse_move(center, None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    cx.simulate_click(center, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_none());
    assert_eq!(gallery.read_with(cx, |g, _| g.story.actions.len()), 1);
    cx.simulate_mouse_move(gpui::Point::default(), None, gpui::Modifiers::none());
    cx.simulate_mouse_move(center, None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
}
