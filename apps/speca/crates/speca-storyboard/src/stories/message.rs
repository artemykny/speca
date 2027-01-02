use crate::{Story, previews::Host};
use components::{Avatar, Bubble, BubbleVariant, Icon, Message, MessageAlign};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Message",
    Icon::Chat,
    "Group conversation content with the sender, avatar and time.",
    { avatar: true, timestamps: true },
    |host, window, _| {
        let t = host.theme();
        let mut incoming = Message::new()
            .header("Alex Lee")
            .bubble(Bubble::new("The navigation draft is ready.").variant(BubbleVariant::Secondary));
        let mut outgoing = Message::new()
            .align(MessageAlign::End)
            .header("You")
            .bubble(Bubble::new("I will review it now."));
        if avatar {
            incoming = incoming.avatar(Avatar::new("AL").render(t));
        }
        if timestamps {
            incoming = incoming.footer("10:30");
            outgoing = outgoing.footer("10:31");
        }
        Message::group()
            .w(px(448.).min(window.viewport_size().width * 0.85))
            .max_w_full()
            .gap_6()
            .child(incoming.render(t))
            .child(outgoing.render(t))
    },
)
.passive();
