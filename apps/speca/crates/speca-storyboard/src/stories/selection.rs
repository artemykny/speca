use super::input;
use crate::{Story, previews::Host};
use components::{Checkbox, Icon, Switch, SwitchSize, UiText};
use gpui::{ClickEvent, Context, Window, div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const CHECKBOX: Story = component!(
    "Checkbox",
    Icon::Checkbox,
    "Include or exclude an item from a selection.",
    { checked: false, disabled: false, invalid: false, inverted: false },
    |host, _, cx| {
        Checkbox::new("include", "Include dependencies", checked)
            .inverted(inverted)
            .disabled(disabled)
            .invalid(invalid)
            .on_click(mock!(cx, on_click => toggle(checked)))
            .render(host.theme())
            .debug_selector(|| "include-dependencies".into())
    },
);

pub(super) const SWITCH: Story = component!(
    "Switch",
    Icon::Toggle,
    "Turn a setting on or off immediately.",
    { size: SwitchSize::Default, checked: false, disabled: false, invalid: false },
    |host, window, cx| {
        let focus = input::focus(window, cx);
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
                Switch::new("completed", checked)
                    .size(size)
                    .disabled(disabled)
                    .invalid(invalid)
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
    },
);

fn toggle<H: Host>(host: &mut H, _: &ClickEvent, _: &mut Window, cx: &mut Context<H>) {
    let checked = !host.enabled("Checked");
    host.set("Checked", checked.into());
    host.log(if checked { "Checked" } else { "Unchecked" });
    cx.notify();
}

#[cfg(all(test, debug_assertions))]
mod tests;
