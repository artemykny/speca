use super::Host;
use components::{Carousel, Orientation, UiText};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let vertical = host.enabled("Vertical");
    let labels = ["Navigation", "Search", "Settings"];
    let length = if vertical { 224. } else { 320. };
    Carousel::new("previews", host.value("Slide"))
        .orientation(if vertical {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .children(labels.map(|label| {
            div()
                .size(px(length))
                .flex()
                .items_center()
                .justify_center()
                .bg(t.card)
                .rounded_lg()
                .border_1()
                .border_color(t.border)
                .p_6()
                .heading_text()
                .font_weight(FontWeight::SEMIBOLD)
                .child(label)
        }))
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
            host.set("Slide", *index);
            host.log(format!("Showing {}", labels[*index]));
            cx.notify();
        }))
        .render(t, window, cx)
        .aria_label("Change previews")
        .debug_selector(|| "slides".into())
        .into_any_element()
}
