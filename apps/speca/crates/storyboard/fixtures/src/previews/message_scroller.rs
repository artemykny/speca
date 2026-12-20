use super::Host;
use components::{Button, ButtonVariant, MessageScroller};
use gpui::{AnyElement, Context, ScrollHandle, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let added = host.value("Added");
    let count = added + 12;
    let scroll = host.state::<ScrollHandle>(cx);
    let messages = MessageScroller::new("messages", scroll.read(cx))
        .label("Review messages")
        .follow(host.enabled("Follow new messages"))
        .gap(16.)
        .padding(16.)
        .children((1..=count).map(|i| {
            div()
                .p_4()
                .bg(t.muted)
                .text_size(px(14.))
                .line_height(px(20.))
                .rounded_lg()
                .child(format!("Review update {i}: file checked."))
        }))
        .render(t, window, cx)
        .flex_1()
        .border_1()
        .border_color(t.border)
        .rounded_lg();
    div()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .h(px(372.))
        .max_h_full()
        .flex()
        .flex_col()
        .gap_4()
        .child(messages)
        .child(
            Button::new("add", "Add message")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.set("Added", added + 1);
                    host.log(format!("Added message {}", count + 1));
                    cx.notify();
                }))
                .render(t)
                .w_full(),
        )
        .into_any_element()
}
