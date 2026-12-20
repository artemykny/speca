use super::Host;
use components::{Button, ButtonSize, ButtonVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub const VARIANT_NAMES: &[&str] = &[
    "Default",
    "Secondary",
    "Outline",
    "Ghost",
    "Destructive",
    "Link",
];

pub const SIZE_NAMES: &[&str] = &["Extra small", "Small", "Default", "Large"];

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    use ButtonSize as Size;
    let variants = [
        ButtonVariant::Default,
        ButtonVariant::Secondary,
        ButtonVariant::Outline,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::Link,
    ];
    let sizes = match host.value("Icon") {
        2 => [
            Size::IconExtraSmall,
            Size::IconSmall,
            Size::Icon,
            Size::IconLarge,
        ],
        _ => [Size::ExtraSmall, Size::Small, Size::Default, Size::Large],
    };
    let count = match host.case() {
        1 => variants.len(),
        2 => sizes.len(),
        _ => 1,
    };
    div()
        .flex()
        .flex_wrap()
        .min_w_0()
        .w_full()
        .max_w(px(576.))
        .justify_center()
        .items_center()
        .gap(px(12.))
        .children((0..count).map(|i| {
            let (variant, size, label) = match host.case() {
                1 => (variants[i], Size::Default, VARIANT_NAMES[i]),
                2 => {
                    let variant = match sizes[i] {
                        Size::ExtraSmall | Size::Small => ButtonVariant::Outline,
                        _ => ButtonVariant::Default,
                    };
                    (variant, sizes[i], SIZE_NAMES[i])
                }
                _ => (
                    variants[host.value("Variant")],
                    sizes[host.value("Size")],
                    "Create change",
                ),
            };
            let mut button = Button::new(("example", i), label)
                .variant(variant)
                .size(size)
                .disabled(host.enabled("Disabled"));
            if host.case() == 0 && host.enabled("Icon") {
                button = button.icon(Icon::Plus);
            }
            button
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.log(format!("Clicked “{label}”"));
                    cx.notify();
                }))
                .render(host.theme())
                .debug_selector(move || format!("example-button-{i}"))
        }))
        .into_any_element()
}
