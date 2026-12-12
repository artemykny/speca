use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Badge, BadgeVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Badge",
    Icon::Tag,
    "Show the status of an entity or a proposed change.",
    render,
)
.cases(&["Playground", "Statuses"])
.controls(&[Control::Choice("Variant", super::VARIANT_NAMES, 0)])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    use BadgeVariant::*;
    if gallery.story.case == 0 {
        let variants = [Default, Secondary, Outline, Ghost, Destructive, Link];
        return Badge::new("Draft")
            .variant(variants[gallery.story.value("Variant")])
            .render(gallery.theme)
            .into_any_element();
    }
    let statuses = [
        ("Draft", Secondary),
        ("In progress", Secondary),
        ("Needs review", Outline),
        ("Approved", Default),
        ("Blocked", Destructive),
    ];
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .children(
            statuses
                .into_iter()
                .map(|(label, variant)| Badge::new(label).variant(variant).render(gallery.theme)),
        )
        .into_any_element()
}
