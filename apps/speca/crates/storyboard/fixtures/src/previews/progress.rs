use super::Host;
use components::{Button, ButtonVariant, Progress};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let value = host.value("Progress") * 25;
    let progress = Progress::new("review", value as f32).label("Files reviewed");
    let progress = if host.enabled("File count") {
        progress.value_text(format!("{} of 4", value / 25))
    } else {
        progress.show_value(true)
    };
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_4()
        .child(progress.render(t))
        .child(
            Button::new(
                "next",
                if value == 100 {
                    "Reset"
                } else {
                    "Review next file"
                },
            )
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(move |host, _, _, cx| {
                let next = (value + 25) % 125;
                host.set("Progress", next / 25);
                host.log(format!("{next}% reviewed"));
                cx.notify();
            }))
            .render(t),
        )
        .into_any_element()
}
