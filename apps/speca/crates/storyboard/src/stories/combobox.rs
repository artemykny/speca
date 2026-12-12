use super::{input, radio_group::STATUSES};
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Combobox, Icon, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Combobox",
    Icon::Search,
    "Filter options as you type, then select or clear a status.",
    render,
)
.controls(&[
    Control::Toggle("Multiple", false),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = gallery.story.enabled("Disabled");
    let multiple = gallery.story.enabled("Multiple");
    let values = gallery.story.state::<Vec<usize>>(cx);
    let id = ("combo-status", values.entity_id());
    let selected = values.read(cx).clone();
    let mut combo = Combobox::new(id, STATUSES)
        .focus_handle(&focus)
        .disabled(disabled)
        .placeholder("Select a status")
        .empty("No status found.")
        .on_clear(cx.listener(|gallery, _, _, cx| {
            gallery
                .story
                .state::<Vec<usize>>(cx)
                .update(cx, |items, _| items.clear());
            gallery.story.log("Cleared statuses");
            cx.notify();
        }))
        .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
            let removed = values.update(cx, |items, _| {
                if multiple && items.contains(index) {
                    items.retain(|i| i != index);
                    return true;
                }
                if !multiple {
                    items.clear();
                }
                items.push(*index);
                false
            });
            gallery.story.log(format!(
                "{} {}",
                if removed { "Removed" } else { "Selected" },
                STATUSES[*index]
            ));
            cx.notify();
        }));
    combo = if multiple {
        combo.chips(selected)
    } else {
        combo.selected(selected.first().copied())
    };
    div()
        .w(px(if multiple { 384. } else { 320. }).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Label::new("Change status")
                .for_control(&focus)
                .disabled(disabled)
                .render(gallery.theme),
        )
        .child(
            combo
                .render(gallery.theme, window, cx)
                .aria_label("Change status"),
        )
        .into_any_element()
}
