use super::Host;
use components::{Avatar, Bubble, BubbleVariant, Message, MessageAlign};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let mut incoming = Message::new()
        .header("Alex Lee")
        .bubble(Bubble::new("The navigation draft is ready.").variant(BubbleVariant::Secondary));
    let mut outgoing = Message::new()
        .align(MessageAlign::End)
        .header("You")
        .bubble(Bubble::new("I will review it now."));
    if host.enabled("Avatar") {
        incoming = incoming.avatar(Avatar::new("AL").render(t));
    }
    if host.enabled("Timestamps") {
        incoming = incoming.footer("10:30");
        outgoing = outgoing.footer("10:31");
    }
    Message::group()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .gap_6()
        .child(incoming.render(t))
        .child(outgoing.render(t))
        .into_any_element()
}
