use super::Host;
use components::MessageScroller;
use gpui::{AnyElement, Context, ScrollHandle, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let scroll = host.state::<ScrollHandle>(cx);
    let messages = MessageScroller::new("messages", scroll.read(cx))
        .label("Review messages")
        .show_jump_buttons(host.enabled("Jump buttons"))
        .gap(16.)
        .padding(16.)
        .children((1..=12).map(|i| {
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
        .h(px(324.))
        .max_h_full()
        .flex()
        .flex_col()
        .child(messages)
        .into_any_element()
}
