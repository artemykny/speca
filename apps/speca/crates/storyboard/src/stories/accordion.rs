use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Accordion, AccordionItem, Icon};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Accordion",
    Icon::Layers,
    "Expand a section to read its answer.",
    render,
)
.controls(&[
    Control::Choice("Section", &["Changes", "Review", "None"], 0),
    Control::Toggle("Disable second", false),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let current = gallery.story.value("Section");
    let labels = ["What is a change?", "How do I review edits?"];
    Accordion::new("questions")
        .item(
            AccordionItem::new(
                labels[0],
                "A named set of edits that you can review together.",
            )
            .open(current == 0),
        )
        .item(
            AccordionItem::new(
                labels[1],
                "Open a change and compare its files before approving it.",
            )
            .open(current == 1)
            .disabled(gallery.story.enabled("Disable second")),
        )
        .on_toggle(cx.listener(move |gallery, index: &usize, _, cx| {
            let close = *index == current;
            gallery.story.set("Section", if close { 2 } else { *index });
            gallery.story.log(format!(
                "{} {}",
                if close { "Closed" } else { "Opened" },
                labels[*index]
            ));
            cx.notify();
        }))
        .render(t)
        .w(px(448.))
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn keyboard_focus_highlights_the_active_accordion_trigger(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Accordion");
    let ring = gallery.read_with(cx, |g, _| g.theme.ring);
    let focused = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, _| {
            window
                .painted_quads()
                .into_iter()
                .find(|quad| quad.border_color == ring)
                .expect("focused trigger border")
                .bounds
        })
    };
    let second = focused(cx);
    cx.simulate_keystrokes("shift-tab");
    assert!(focused(cx).top() < second.top());
}
