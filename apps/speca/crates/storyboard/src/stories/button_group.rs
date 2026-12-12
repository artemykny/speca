use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, ButtonGroup, ButtonVariant, Icon, Orientation};
use gpui::{AnyElement, Context, Window, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Button group",
    Icon::Button,
    "Group related actions around a shared value.",
    render,
)
.controls(&[Control::Toggle("Vertical", false)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let zoom = gallery.story.value_or("Zoom", 100);
    let action = |id, label, glyph, next: usize| {
        Button::new(id, glyph)
            .variant(ButtonVariant::Outline)
            .disabled(!(50..=150).contains(&next))
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.story.set("Zoom", next);
                gallery.story.log(format!("Zoom {next}%"));
                cx.notify();
            }))
            .aria_label(label)
    };
    ButtonGroup::new("zoom-controls")
        .orientation(if gallery.story.enabled("Vertical") {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .button(action("out", "Zoom out", "−", zoom - 10))
        .text(format!("{zoom}%"))
        .button(action("in", "Zoom in", "+", zoom + 10))
        .render(t)
        .aria_label("Zoom controls")
        .into_any_element()
}
