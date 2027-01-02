use super::Host;
use super::{
    input,
    radio_group::{STATUSES, select},
};
use components::{Label, NativeSelect, SelectOption};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = host.enabled("Disabled");
    let id = ("native-status", host.state::<()>(cx).entity_id());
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
                .render(host.theme()),
        )
        .child(
            NativeSelect::new(id, options)
                .selected(host.value("Status"))
                .focus_handle(&focus)
                .small(host.enabled("Small"))
                .pinned(host.enabled("Pin open"))
                .disabled(disabled)
                .on_select(cx.listener(select))
                .render(host.theme(), window, cx)
                .aria_label("Change status"),
        )
        .into_any_element()
}
