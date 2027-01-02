use super::Host;
use super::{input, radio_group::STATUSES};
use components::{Combobox, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = host.enabled("Disabled");
    let multiple = host.case() == 2;
    let values = host.state_with(cx, || match host.case() {
        1 => vec![1],
        2 => vec![0, 1],
        _ => Vec::new(),
    });
    let id = ("combo-status", values.entity_id());
    let selected = values.read(cx).clone();
    let options = if host.case() == 4 {
        &[][..]
    } else {
        &STATUSES[..]
    };
    let mut combo = Combobox::new(id, options.iter().copied())
        .pinned(matches!(host.case(), 3 | 4))
        .focus_handle(&focus)
        .small(host.enabled("Small"))
        .disabled(disabled)
        .placeholder("Select a status")
        .empty("No status found.")
        .on_clear(cx.listener(|host, _, _, cx| {
            host.state::<Vec<usize>>(cx)
                .update(cx, |items, _| items.clear());
            host.log("Cleared statuses");
            cx.notify();
        }))
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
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
            host.log(format!(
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
                .render(host.theme()),
        )
        .child(
            combo
                .render(host.theme(), window, cx)
                .debug_selector(|| "status-combobox".into())
                .aria_label("Change status"),
        )
        .into_any_element()
}
