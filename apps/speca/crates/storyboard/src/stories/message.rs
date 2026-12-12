use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Avatar, Bubble, BubbleVariant, Icon, Message, MessageAlign};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Message",
    Icon::Chat,
    "Group conversation content with the sender, avatar and time.",
    render,
)
.controls(&[
    Control::Toggle("Avatar", true),
    Control::Toggle("Timestamps", true),
])
.passive();

fn render(gallery: &Gallery, window: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let mut incoming = Message::new()
        .header("Alex Lee")
        .bubble(Bubble::new("The navigation draft is ready.").variant(BubbleVariant::Secondary));
    let mut outgoing = Message::new()
        .align(MessageAlign::End)
        .header("You")
        .bubble(Bubble::new("I will review it now."));
    if gallery.story.enabled("Avatar") {
        incoming = incoming.avatar(Avatar::new("AL").render(t));
    }
    if gallery.story.enabled("Timestamps") {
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn a_footer_keeps_the_top_avatar_aligned_with_the_header(cx: &mut gpui::TestAppContext) {
    struct WithFooter;
    impl Render for WithFooter {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = components::Theme::light();
            Message::new()
                .avatar(
                    Avatar::new("AL")
                        .render(theme)
                        .debug_selector(|| "avatar".into()),
                )
                .avatar_at_top(true)
                .header(
                    gpui::div()
                        .debug_selector(|| "sender".into())
                        .child("Alex Lee"),
                )
                .bubble(Bubble::new("Ready for review"))
                .footer("10:30")
                .render(theme)
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| WithFooter);
    let avatar = cx.debug_bounds("avatar").unwrap();
    let sender = cx.debug_bounds("sender").unwrap();
    assert_eq!(avatar.top(), sender.top());
}
