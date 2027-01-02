use super::Host;
use super::input;
use components::{Label, Select};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub const STATUSES: [&str; 3] = ["Draft", "In review", "Completed"];

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = host.enabled("Disabled");
    let id = ("status", host.state::<()>(cx).entity_id());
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
        .child(label.render(host.theme()))
        .child(
            Select::new(id, STATUSES)
                .selected(host.value("Status"))
                .focus_handle(&focus)
                .small(host.enabled("Small"))
                .pinned(host.enabled("Pin open"))
                .disabled(disabled)
                .on_select(cx.listener(|host, index: &usize, _, cx| {
                    host.set("Status", *index);
                    host.log(format!("Selected {}", STATUSES[*index]));
                    cx.notify();
                }))
                .render(host.theme(), window, cx)
                .debug_selector(|| "status-select".into())
                .aria_label("Status"),
        )
        .into_any_element()
}
