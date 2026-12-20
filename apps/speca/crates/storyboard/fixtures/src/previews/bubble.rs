use super::Host;
use components::{Bubble, BubbleReactions, BubbleVariant, MessageAlign};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, _: &mut Context<H>) -> AnyElement {
    let variant = [
        BubbleVariant::Default,
        BubbleVariant::Secondary,
        BubbleVariant::Muted,
        BubbleVariant::Tinted,
        BubbleVariant::Outline,
        BubbleVariant::Ghost,
        BubbleVariant::Destructive,
    ][host.value("Variant")];
    let mut reply = Bubble::new("Yes, I have added the final edits.")
        .align(MessageAlign::End)
        .variant(variant);
    if host.enabled("Reaction") {
        reply = reply.reactions(BubbleReactions::new("👍 2"));
    }
    Bubble::group()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .child(
            Bubble::new("Is the navigation draft ready?")
                .variant(BubbleVariant::Secondary)
                .render(host.theme()),
        )
        .child(reply.render(host.theme()))
        .into_any_element()
}
