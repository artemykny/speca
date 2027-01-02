use super::Host;
use components::{Icon, Toggle, ToggleSize, ToggleVariant, UiText};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let bold = host.enabled("Pressed");
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(
            Toggle::new("bold", "Bold text", bold)
                .icon(Icon::TextB)
                .variant(if host.enabled("Outline") {
                    ToggleVariant::Outline
                } else {
                    ToggleVariant::Default
                })
                .size(
                    [ToggleSize::Small, ToggleSize::Default, ToggleSize::Large][host.value("Size")],
                )
                .disabled(host.enabled("Disabled"))
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.set("Pressed", usize::from(!bold));
                    host.log(if bold { "Normal weight" } else { "Bold" });
                    cx.notify();
                }))
                .render(t)
                .debug_selector(|| "bold-toggle".into()),
        )
        .child(
            div()
                .ui_text()
                .when(bold, |s| s.font_weight(FontWeight::BOLD))
                .child("Preview text"),
        )
        .into_any_element()
}
