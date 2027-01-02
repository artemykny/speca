use crate::{Story, previews::Host};
use components::{Badge, BadgeVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Badge",
    Icon::Tag,
    "Show the status of an entity or a proposed change.",
    { variant: BadgeVariant::Default, label: text("Draft") },
    |host, _, _| Badge::new(label).variant(variant).render(host.theme()),
    "Statuses" => statuses,
)
.passive();

fn statuses<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    use BadgeVariant::*;
    let statuses = [
        ("Draft", Secondary),
        ("In progress", Accent),
        ("Needs review", Outline),
        ("Approved", Default),
        ("Blocked", Destructive),
    ];
    div()
        .flex()
        .flex_wrap()
        .min_w_0()
        .w_full()
        .justify_center()
        .gap(px(8.))
        .children(
            statuses
                .into_iter()
                .map(|(label, variant)| Badge::new(label).variant(variant).render(host.theme())),
        )
        .into_any_element()
}
