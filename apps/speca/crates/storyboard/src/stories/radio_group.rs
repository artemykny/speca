use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, RadioGroup};
use gpui::{AnyElement, Context, Window, prelude::*};

pub(super) const STATUSES: [&str; 3] = ["Draft", "In review", "Approved"];

pub(super) const STORY: Story = Story::component(
    "Radio group",
    Icon::CheckCircle,
    "Choose one status with a click or an arrow key.",
    render,
)
.controls(&[
    Control::Choice("Status", &STATUSES, 0),
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
]);

pub(super) fn select(
    gallery: &mut Gallery,
    index: &usize,
    _: &mut Window,
    cx: &mut Context<Gallery>,
) {
    gallery.story.set("Status", *index);
    gallery.story.log(format!("Selected {}", STATUSES[*index]));
    cx.notify();
}

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    RadioGroup::new("status", STATUSES, gallery.story.value("Status"))
        .disabled(gallery.story.enabled("Disabled"))
        .invalid(gallery.story.enabled("Invalid"))
        .on_select(cx.listener(select))
        .render(gallery.theme)
        .aria_label("Change status")
        .into_any_element()
}
