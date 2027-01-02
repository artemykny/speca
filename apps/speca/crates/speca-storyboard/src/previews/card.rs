use super::Host;
use components::{Badge, BadgeVariant, Card, CardSize};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    Card::new()
        .size(if host.enabled("Compact") {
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
