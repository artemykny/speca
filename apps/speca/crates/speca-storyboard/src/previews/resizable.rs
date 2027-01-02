use super::Host;
use components::{Orientation, Resizable, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let vertical = host.enabled("Vertical");
    let panel = |label: &'static str| {
        div()
            .size_full()
            .flex()
            .ui_text()
            .p_3()
            .items_center()
            .justify_center()
            .child(
                div()
                    .min_w_0()
                    .debug_selector(|| label.to_string())
                    .child(label),
            )
    };
    let percentage = host.value_or("Split", 35);
    Resizable::new(
        "split",
        percentage as f32 / 100.,
        panel("Files"),
        panel("Change preview"),
    )
    .orientation(if vertical {
        Orientation::Vertical
    } else {
        Orientation::Horizontal
    })
    .minimums(0.2, 0.3)
    .grip(host.enabled("Handle"))
    .on_resize(cx.listener(|host, fraction: &f32, _, cx| {
        let pct = (fraction * 100.).round() as usize;
        if pct != host.value_or("Split", 35) {
            host.set("Split", pct);
            host.log(format!("Files {pct}%"));
            cx.notify();
        }
    }))
    .render(t, window, cx)
    .w(px(if vertical { 200. } else { 512. }).min(window.viewport_size().width * 0.85))
    .debug_selector(|| "resize-example".into())
    .h(px(256.))
    .max_w_full()
    .max_h_full()
    .border_1()
    .border_color(t.border)
    .rounded_lg()
    .into_any_element()
}
