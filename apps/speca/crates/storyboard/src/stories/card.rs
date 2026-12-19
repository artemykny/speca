use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Badge, BadgeVariant, Card, CardSize, Icon};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Card",
    Icon::Box,
    "Group related information and actions.",
    render,
)
.controls(&[Control::Toggle("Compact", false)])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    Card::new()
        .size(if gallery.story.enabled("Compact") {
            CardSize::Small
        } else {
            CardSize::Default
        })
        .title("Update navigation")
        .description("Group related files by feature.")
        .action(
            Badge::new("Draft")
                .variant(BadgeVariant::Secondary)
                .render(t),
        )
        .render(t)
        .w(px(320.))
        .into_any_element()
}
