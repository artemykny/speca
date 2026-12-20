use super::Host;
use components::{Checkbox, Switch, SwitchSize, UiText};
use gpui::{AnyElement, ClickEvent, Context, Window, div, prelude::*, px};

fn toggle<H: Host>(host: &mut H, _: &ClickEvent, _: &mut Window, cx: &mut Context<H>) {
    let checked = !host.enabled("Checked");
    host.set("Checked", checked.into());
    host.log(if checked { "Checked" } else { "Unchecked" });
    cx.notify();
}

pub fn checkbox<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    Checkbox::new("include", "Include dependencies", host.enabled("Checked"))
        .inverted(host.enabled("Inverted"))
        .disabled(host.enabled("Disabled"))
        .invalid(host.enabled("Invalid"))
        .on_click(cx.listener(toggle))
        .render(host.theme())
        .debug_selector(|| "include-dependencies".into())
        .into_any_element()
}

pub fn switch<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = super::input::focus(window, cx);
    let disabled = host.enabled("Disabled");
    let action = || {
        let focus = focus.clone();
        cx.listener(move |host, event, window, cx| {
            window.focus(&focus, cx);
            toggle(host, event, window, cx);
            cx.stop_propagation();
        })
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .ui_text()
        .line_height(px(16.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(
            Switch::new("completed", host.enabled("Checked"))
                .size([SwitchSize::Default, SwitchSize::Small][host.value("Size")])
                .disabled(disabled)
                .invalid(host.enabled("Invalid"))
                .on_click(action())
                .render(host.theme())
                .debug_selector(|| "completed-switch".into())
                .when(!disabled, |s| s.track_focus(&focus))
                .aria_label("Show completed changes"),
        )
        .child(
            div()
                .id("switch-label")
                .when(!disabled, |s| s.cursor_pointer().on_click(action()))
                .child("Show completed changes"),
        )
        .into_any_element()
}
