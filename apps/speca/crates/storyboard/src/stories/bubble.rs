use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Bubble, BubbleReactions, BubbleVariant, Icon, MessageAlign};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Bubble",
    Icon::Chat,
    "Compare incoming and outgoing message styles.",
    render,
)
.controls(&[
    Control::Choice(
        "Variant",
        &[
            "Default",
            "Secondary",
            "Muted",
            "Tinted",
            "Outline",
            "Ghost",
            "Destructive",
        ],
        0,
    ),
    Control::Toggle("Reaction", false),
])
.passive();

fn render(gallery: &Gallery, window: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let variant = [
        BubbleVariant::Default,
        BubbleVariant::Secondary,
        BubbleVariant::Muted,
        BubbleVariant::Tinted,
        BubbleVariant::Outline,
        BubbleVariant::Ghost,
        BubbleVariant::Destructive,
    ][gallery.story.value("Variant")];
    let mut reply = Bubble::new("Yes, I have added the final edits.")
        .align(MessageAlign::End)
        .variant(variant);
    if gallery.story.enabled("Reaction") {
        reply = reply.reactions(BubbleReactions::new("👍 2"));
    }
    Bubble::group()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .child(
            Bubble::new("Is the navigation draft ready?")
                .variant(BubbleVariant::Secondary)
                .render(gallery.theme),
        )
        .child(reply.render(gallery.theme))
        .into_any_element()
}
