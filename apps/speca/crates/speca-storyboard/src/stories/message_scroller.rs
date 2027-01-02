use crate::{Story, previews::Host};
use components::{Icon, MessageScroller};
use gpui::{ScrollHandle, div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Message scroller",
    Icon::ArrowDown,
    "Scroll through a conversation with optional shortcuts to the first and last message.",
    { jump_buttons: true },
    |host, window, cx| {
        let t = host.theme();
        let scroll = host.state::<ScrollHandle>(cx);
        let messages = MessageScroller::new("messages", scroll.read(cx))
            .label("Review messages")
            .show_jump_buttons(jump_buttons)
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
    },
)
.passive();

#[cfg(test)]
mod tests;
