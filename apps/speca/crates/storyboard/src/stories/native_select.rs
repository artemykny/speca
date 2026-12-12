use super::{
    input,
    radio_group::{STATUSES, select},
};
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Label, NativeSelect, SelectOption};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Native select",
    Icon::ChevronDown,
    "Organize related options under a group label.",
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
    let id = ("native-status", gallery.story.state::<()>(cx).entity_id());
    let options = [
        SelectOption::new(STATUSES[0]).group("In progress"),
        SelectOption::new(STATUSES[1]).group("In progress"),
        SelectOption::new(STATUSES[2]),
    ];
    div()
        .w(px(320.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .items_start()
        .gap_2()
        .child(
            Label::new("Change status")
                .for_control(&focus)
                .disabled(disabled)
                .render(gallery.theme),
        )
        .child(
            NativeSelect::new(id, options)
                .selected(gallery.story.value("Status"))
                .focus_handle(&focus)
                .small(gallery.story.enabled("Small"))
                .disabled(disabled)
                .on_select(cx.listener(select))
                .render(gallery.theme, window, cx)
                .aria_label("Change status"),
        )
        .into_any_element()
}
