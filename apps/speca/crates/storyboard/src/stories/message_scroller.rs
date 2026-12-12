use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, ButtonVariant, Icon, MessageScroller};
use gpui::{AnyElement, Context, ScrollHandle, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Message scroller",
    Icon::ArrowDown,
    "Follow new messages or jump to either end of the conversation.",
    render,
)
.controls(&[Control::Toggle("Follow new messages", false)]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let added = gallery.story.value("Added");
    let count = added + 12;
    let scroll = gallery.story.state::<ScrollHandle>(cx);
    let messages = MessageScroller::new("messages", scroll.read(cx))
        .label("Review messages")
        .follow(gallery.story.enabled("Follow new messages"))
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
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.story.set("Added", added + 1);
                    gallery.story.log(format!("Added message {}", count + 1));
                    cx.notify();
                }))
                .render(t)
                .w_full(),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoryState;
    use gpui::{TestAppContext, size};

    #[gpui::test]
    fn appends_keep_the_scroll_position_unless_following_at_the_end(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 0);
            gallery
        });
        cx.simulate_resize(size(px(1160.), px(780.)));
        let handle = gallery.update(cx, |gallery, cx| {
            gallery.story.state::<ScrollHandle>(cx).read(cx).clone()
        });
        let initial = handle.max_offset().y;
        assert!(initial > px(0.));
        assert_eq!(handle.offset().y, -initial);
        gallery.update(cx, |gallery, cx| {
            gallery.story.set("Added", 1);
            cx.notify();
        });
        cx.run_until_parked();
        assert!(handle.max_offset().y > initial);
        assert_eq!(handle.offset().y, -initial);
        handle.scroll_to_bottom();
        gallery.update(cx, |gallery, cx| {
            gallery.story.set("Follow new messages", 1);
            cx.notify();
        });
        cx.run_until_parked();
        gallery.update(cx, |gallery, cx| {
            gallery.story.set("Added", 2);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(handle.offset().y, -handle.max_offset().y);
        handle.set_offset(Default::default());
        gallery.update(cx, |gallery, cx| {
            gallery.story.set("Added", 3);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(handle.offset().y, px(0.));
    }
}
