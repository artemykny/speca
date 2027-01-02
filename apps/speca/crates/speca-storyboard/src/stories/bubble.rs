use crate::{Story, previews::Host};
use components::{Bubble, BubbleReactions, BubbleVariant, Icon, MessageAlign};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Bubble",
    Icon::Chat,
    "Compare incoming and outgoing message styles.",
    { variant: BubbleVariant::Default, reaction: false },
    |host, window, _| {
        let mut reply = Bubble::new("Yes, I have added the final edits.")
            .align(MessageAlign::End)
            .variant(variant);
        if reaction {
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
    },
)
.passive();
