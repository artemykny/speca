use super::Host;
use components::RadioGroup;
use gpui::{AnyElement, Context, Window, prelude::*};

pub const STATUSES: [&str; 3] = ["Draft", "In review", "Approved"];

pub(super) fn select<H: Host>(host: &mut H, index: &usize, _: &mut Window, cx: &mut Context<H>) {
    host.set("Status", *index);
    host.log(format!("Selected {}", STATUSES[*index]));
    cx.notify();
}

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    RadioGroup::new("status", STATUSES, host.value("Status"))
        .disabled(host.enabled("Disabled"))
        .invalid(host.enabled("Invalid"))
        .on_select(cx.listener(select))
        .render(host.theme())
        .aria_label("Change status")
        .into_any_element()
}
