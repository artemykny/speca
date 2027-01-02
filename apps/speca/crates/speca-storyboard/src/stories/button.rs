use crate::{Gallery, Story, previews::Host};
use components::{Button, ButtonSize, ButtonVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use storyboard::{component, mock, options};
use strum::{VariantArray, VariantNames};

pub(super) const STORY: Story = component!(
    "Button",
    Icon::Button,
    "Trigger an action with a click or a key press.",
    {
        variant: ButtonVariant::Default,
        size: Size::Default,
        icon: IconMode::None,
        disabled: false,
        label: text("Create change"),
        muted: false,
    },
    |host, _, cx| {
        example(host, cx, 0, label, |button| {
            let button = button.variant(variant).size(size.for_icon(icon)).disabled(disabled);
            match icon {
                IconMode::None => button,
                _ => button.icon(Icon::Plus),
            }
        }).when(muted, |button| button.text_color(host.theme().muted_foreground))
    },
    "Variants" => row(Button::variant),
    "Sizes" => row(size_example),
);

#[derive(Clone, Copy, VariantArray, VariantNames)]
enum IconMode {
    None,
    Leading,
    Only,
}

// The component combines size and icon-only layout. Keep them independent here.
#[derive(Clone, Copy, VariantArray, VariantNames)]
enum Size {
    #[strum(serialize = "Extra small")]
    ExtraSmall,
    Small,
    Default,
    Large,
}

impl Size {
    fn for_icon(self, icon: IconMode) -> ButtonSize {
        use ButtonSize::*;
        let (text, square) = match self {
            Self::ExtraSmall => (ExtraSmall, IconExtraSmall),
            Self::Small => (Small, IconSmall),
            Self::Default => (Default, Icon),
            Self::Large => (Large, IconLarge),
        };
        if matches!(icon, IconMode::Only) {
            square
        } else {
            text
        }
    }
}

fn size_example(button: Button, size: Size) -> Button {
    let variant = match size {
        Size::ExtraSmall | Size::Small => ButtonVariant::Outline,
        _ => ButtonVariant::Default,
    };
    button.variant(variant).size(size.for_icon(IconMode::None))
}

fn example(
    host: &Gallery,
    cx: &Context<Gallery>,
    i: usize,
    label: impl Into<gpui::SharedString>,
    style: impl FnOnce(Button) -> Button,
) -> gpui::Stateful<gpui::Div> {
    style(Button::new(("example", i), label))
        .on_click(mock!(cx, on_click))
        .render(host.theme())
        .debug_selector(move || format!("example-button-{i}"))
}

fn row<T: Copy + VariantArray + VariantNames>(
    host: &Gallery,
    _: &mut Window,
    cx: &mut Context<Gallery>,
    style: fn(Button, T) -> Button,
) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .min_w_0()
        .w_full()
        .max_w(px(576.))
        .justify_center()
        .items_center()
        .gap(px(12.))
        .children(
            options::<T>()
                .enumerate()
                .map(|(i, (value, label))| example(host, cx, i, label, move |b| style(b, value))),
        )
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests;
