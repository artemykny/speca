use super::VARIANT_NAMES;
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, ButtonSize, ButtonVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

const SIZE_NAMES: &[&str] = &["Extra small", "Small", "Default", "Large"];

pub(super) const STORY: Story = Story::component(
    "Button",
    Icon::Button,
    "Trigger an action with a click or a key press.",
    render,
)
.cases(&["Playground", "Variants", "Sizes"])
.controls(&[
    Control::Choice("Variant", VARIANT_NAMES, 0),
    Control::Choice("Size", SIZE_NAMES, 2),
    Control::Choice("Icon", &["None", "Leading", "Only"], 0),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    use ButtonSize as Size;
    let state = &gallery.story;
    let variants = [
        ButtonVariant::Default,
        ButtonVariant::Secondary,
        ButtonVariant::Outline,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::Link,
    ];
    let sizes = match state.value("Icon") {
        2 => [
            Size::IconExtraSmall,
            Size::IconSmall,
            Size::Icon,
            Size::IconLarge,
        ],
        _ => [Size::ExtraSmall, Size::Small, Size::Default, Size::Large],
    };
    let count = match state.case {
        1 => variants.len(),
        2 => sizes.len(),
        _ => 1,
    };
    div()
        .flex()
        .flex_wrap()
        .max_w(px(576.))
        .justify_center()
        .items_center()
        .gap(px(12.))
        .children((0..count).map(|i| {
            let (variant, size, label) = match state.case {
                1 => (variants[i], Size::Default, VARIANT_NAMES[i]),
                2 => {
                    let variant = match sizes[i] {
                        Size::ExtraSmall | Size::Small => ButtonVariant::Outline,
                        _ => ButtonVariant::Default,
                    };
                    (variant, sizes[i], SIZE_NAMES[i])
                }
                _ => (
                    variants[state.value("Variant")],
                    sizes[state.value("Size")],
                    "Create change",
                ),
            };
            let label = if state.case == 1 {
                label.to_lowercase()
            } else {
                label.to_owned()
            };
            let mut button = Button::new(("example", i), label.clone())
                .variant(variant)
                .size(size)
                .disabled(state.enabled("Disabled"));
            if state.case == 0 && state.enabled("Icon") {
                button = button.icon(Icon::Plus);
            }
            button
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.story.log(format!("Clicked “{label}”"));
                    cx.notify();
                }))
                .render(gallery.theme)
                .debug_selector(move || format!("example-button-{i}"))
        }))
        .into_any_element()
}
