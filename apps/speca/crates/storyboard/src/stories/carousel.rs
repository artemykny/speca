use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Carousel, Icon, Orientation};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Carousel",
    Icon::ArrowRight,
    "Browse slides with the arrows, keyboard or a swipe.",
    render,
)
.controls(&[
    Control::Choice("Slide", &["Navigation", "Search", "Settings"], 0),
    Control::Toggle("Vertical", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let vertical = gallery.story.enabled("Vertical");
    let labels = ["Navigation", "Search", "Settings"];
    let length = if vertical { 224. } else { 320. };
    Carousel::new("previews", gallery.story.value("Slide"))
        .orientation(if vertical {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .children(labels.map(|label| {
            div()
                .size(px(length))
                .flex()
                .items_center()
                .justify_center()
                .bg(t.card)
                .rounded_lg()
                .border_1()
                .border_color(t.border)
                .p_6()
                .text_size(px(18.))
                .line_height(px(28.))
                .font_weight(FontWeight::MEDIUM)
                .child(label)
        }))
        .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
            gallery.story.set("Slide", *index);
            gallery.story.log(format!("Showing {}", labels[*index]));
            cx.notify();
        }))
        .render(t, window, cx)
        .aria_label("Change previews")
        .debug_selector(|| "slides".into())
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn keyboard_navigation_reverses_at_both_ends(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Carousel");
    for (keys, slide) in [("right right", 2), ("left", 1), ("left", 0), ("right", 1)] {
        cx.simulate_keystrokes(keys);
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Slide"), slide));
    }
}
