use super::Host;
use components::{Badge, BadgeVariant};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    use BadgeVariant::*;
    if host.case() == 0 {
        let variants = [
            Default,
            Secondary,
            Outline,
            Ghost,
            Destructive,
            Link,
            Accent,
        ];
        return Badge::new("Draft")
            .variant(variants[host.value("Variant")])
            .render(host.theme())
            .into_any_element();
    }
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
