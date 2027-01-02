use crate::{Story, previews::Host};
use components::{Carousel, Icon, Orientation, UiText};
use gpui::{FontWeight, div, prelude::*, px};
use storyboard::{component, mock};

const SLIDES: [&str; 3] = ["Navigation", "Search", "Settings"];

pub(super) const STORY: Story = component!(
    "Carousel",
    Icon::ArrowRight,
    "Browse slides with the arrows, keyboard or a swipe.",
    { slide: choice(&SLIDES, 0), vertical: false },
    "Horizontal" => |host, window, cx| {
        let t = host.theme();
        let length = if vertical { 224. } else { 320. };
        Carousel::new("previews", slide)
            .orientation(if vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .children(SLIDES.map(|label| {
                div()
                    .size(px(length))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(t.card)
                    .rounded_lg()
                    .border_1()
                    .border_color(t.border)
                    .p_6()
                    .heading_text()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label)
            }))
            .on_select(mock!(cx, on_select => select(slide)))
            .render(t, window, cx)
            .aria_label("Change previews")
            .debug_selector(|| "slides".into())
    },
    "Vertical" => props(vertical: true),
);

#[cfg(test)]
mod tests;
