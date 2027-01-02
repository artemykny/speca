use super::{input, radio_group::STATUSES};
use crate::{Story, previews::Host};
use components::{Combobox, Icon, Label};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Combobox",
    Icon::Search,
    "A searchable picker with one selection or multiple chips.",
    {
        small: false,
        disabled: false,
        pin_open: false,
        no_options: false,
        placeholder: text("Select a status"),
        empty: text("No status found."),
    },
    "Default" => |host, window, cx| {
        let focus = input::focus(window, cx);
        let values = host.state::<Selection>(cx);
        let id = ("combo-status", values.entity_id());
        let multiple = values.read(cx).multiple;
        let options = if no_options { &[][..] } else { &STATUSES[..] };
        let selected = if no_options { vec![] } else { values.read(cx).items.clone() };
        let combo = Combobox::new(id, options.iter().copied())
            .pinned(pin_open)
            .focus_handle(&focus)
            .small(small)
            .disabled(disabled)
            .placeholder(placeholder)
            .empty(empty)
            .on_clear(cx.listener(|host, _, _, cx| {
                host.state::<Selection>(cx)
                    .update(cx, |selection, _| selection.items.clear());
                host.log("Cleared statuses");
                cx.notify();
            }))
            .on_select(cx.listener(move |host, index: &usize, _, cx| {
                let removed = values.update(cx, |selection, _| {
                    let items = &mut selection.items;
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
                host.log(format!(
                    "{} {}",
                    if removed { "Removed" } else { "Selected" },
                    STATUSES[*index]
                ));
                cx.notify();
            }));
        let combo = if multiple {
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
                    .render(host.theme()),
            )
            .child(
                combo
                    .render(host.theme(), window, cx)
                    .debug_selector(|| "status-combobox".into())
                    .aria_label("Change status"),
            )
    },
    "Selected" => state(Selection { multiple: false, items: vec![1] }),
    "Chips" => state(Selection { multiple: true, items: vec![0, 1] }),
    "Open" => props(pin_open: true),
    "Empty" => props(pin_open: true, no_options: true),
);

#[derive(Default)]
struct Selection {
    multiple: bool,
    items: Vec<usize>,
}

#[cfg(all(test, debug_assertions))]
mod tests;
