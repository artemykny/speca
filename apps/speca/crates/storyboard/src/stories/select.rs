use super::input;
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Label, Select};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

const STATUSES: [&str; 3] = ["Draft", "In review", "Completed"];
pub(super) const STORY: Story = Story::component(
    "Select",
    Icon::ChevronDown,
    "Choose a change status from a list.",
    render,
)
.controls(&[
    Control::Choice("Status", &STATUSES, 0),
    Control::Toggle("Small", false),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = gallery.story.enabled("Disabled");
    let id = ("status", gallery.story.state::<()>(cx).entity_id());
    let label = Label::new("Status");
    let label = if disabled {
        label
    } else {
        label.for_control(&focus)
    };
    div()
        .w(px(224.))
        .flex()
        .flex_col()
        .gap_2()
        .child(label.render(gallery.theme))
        .child(
            Select::new(id, STATUSES)
                .selected(gallery.story.value("Status"))
                .focus_handle(&focus)
                .small(gallery.story.enabled("Small"))
                .disabled(disabled)
                .on_select(cx.listener(|gallery, index: &usize, _, cx| {
                    gallery.story.set("Status", *index);
                    gallery.story.log(format!("Selected {}", STATUSES[*index]));
                    cx.notify();
                }))
                .render(gallery.theme, window, cx)
                .debug_selector(|| "status-select".into())
                .aria_label("Status"),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn arrows_stop_at_the_ends_of_the_list(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_keystrokes("down end down enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), 2);
    cx.simulate_keystrokes("down home up enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), 0);
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn popup_keeps_the_trigger_visible_and_insets_every_option(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, size};
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    for (height, small, above) in [(780., 0, false), (240., 1, true)] {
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
            cx.simulate_click(trigger.center(), Modifiers::none());
            let popup = cx.debug_bounds("picker-popup").unwrap();
            assert_eq!(popup.left(), trigger.left());
            assert_eq!(popup.size, size(trigger.size.width, px(104.)));
            if above {
                assert_eq!(popup.bottom(), trigger.top() - px(4.));
            } else {
                assert_eq!(popup.top(), trigger.bottom() + px(4.));
            }
            let option = cx.debug_bounds(selector).unwrap();
            assert_eq!(option.left(), popup.left() + px(4.));
            assert_eq!(option.right(), popup.right() - px(4.));
            assert_eq!(option.top(), popup.top() + px(4. + index as f32 * 32.));
            assert_eq!(option.size.height, px(32.));
            cx.simulate_click(option.center(), Modifiers::none());
            assert!(cx.debug_bounds("picker-popup").is_none());
            assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), index);
        }
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn popup_follows_its_trigger_when_the_window_shrinks(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_keystrokes("down");
    cx.simulate_resize(gpui::size(px(740.), px(240.)));
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    let trigger = cx.debug_bounds("status-select").unwrap();
    let popup = cx.debug_bounds("picker-popup").unwrap();
    assert_eq!(popup.left(), trigger.left());
    assert_eq!(popup.bottom(), trigger.top() - px(4.));
}
