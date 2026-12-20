use super::Host;
use components::{Input, InputSize, TextInput};
use gpui::{AnyElement, Context, FocusHandle, Window, div, prelude::*, px};

pub(super) fn focus<H: Host>(window: &mut Window, cx: &mut Context<H>) -> FocusHandle {
    components::control_focus("label-focus", window, cx)
}

pub(super) fn change<H: Host>(
    cx: &Context<H>,
) -> impl Fn(&String, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|host, text: &String, _, cx| {
        host.state::<Option<String>>(cx)
            .update(cx, |value, _| *value = Some(text.clone()));
        host.set("Submitted", 0);
        host.log(format!("Edited · {} characters", text.chars().count()));
        cx.notify();
    })
}

pub fn value<H: Host>(host: &H, cx: &mut Context<H>) -> String {
    host.state::<Option<String>>(cx)
        .read(cx)
        .clone()
        .unwrap_or_default()
}

pub(super) fn description<H: Host, const MULTILINE: bool>(
    host: &H,
    cx: &mut Context<H>,
) -> TextInput<MULTILINE> {
    let invalid = host.enabled("Invalid");
    let value = host
        .state::<Option<String>>(cx)
        .read(cx)
        .clone()
        .unwrap_or_else(|| {
            if invalid {
                "Incomplete description".to_owned()
            } else {
                String::new()
            }
        });
    TextInput::new("description", value)
        .disabled(host.enabled("Disabled"))
        .invalid(invalid)
        .placeholder("Describe the change")
        .on_change(change(cx))
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let input: Input = description(host, cx);
    div()
        .w(px(288.))
        .child(
            input
                .size([InputSize::Default, InputSize::Small][host.value("Size")])
                .on_submit(cx.listener(|host, value: &String, _, cx| {
                    host.log(format!("Submitted “{value}”"));
                    cx.notify();
                }))
                .render(host.theme(), window, cx)
                .debug_selector(|| "description-input".into())
                .aria_label("Change description"),
        )
        .into_any_element()
}
