use super::Host;
use components::{Icon, Orientation, Toggle, ToggleGroup, ToggleVariant, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let current = host.value("Alignment");
    let controls = [
        ("Align left", Icon::TextAlignLeft),
        ("Align center", Icon::TextAlignCenter),
        ("Align right", Icon::TextAlignRight),
    ];
    let group = ToggleGroup::new(
        "alignment",
        controls.into_iter().enumerate().map(|(i, (label, icon))| {
            Toggle::new(i, label, i == current)
                .icon(icon)
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.set("Alignment", i);
                    host.log(label);
                    cx.notify();
                }))
        }),
    );
    let group = if host.enabled("Joined") {
        group.spacing(0.)
    } else {
        group
    };
    div()
        .flex()
        .flex_col()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .items_start()
        .gap_4()
        .child(
            group
                .variant(ToggleVariant::Outline)
                .orientation(if host.enabled("Vertical") {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                })
                .render(t)
                .aria_label("Text alignment"),
        )
        .child(
            div()
                .w_full()
                .rounded(px(components::Theme::RADIUS_LG))
                .border_1()
                .border_color(t.border)
                .p_3()
                .ui_text()
                .when(current == 1, |s| s.text_center())
                .when(current == 2, |s| s.text_right())
                .child("Preview text"),
        )
        .into_any_element()
}
