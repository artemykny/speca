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
