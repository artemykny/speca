use super::input;
use crate::{Gallery, catalog::Story};
use components::{Icon, Textarea};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Textarea",
    Icon::TextAlignLeft,
    "Write a description across multiple lines.",
    render,
)
.controls(input::STATES);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let area: Textarea = input::description(gallery, cx);
    div()
        .w(px(288.))
        .child(
            area.render(gallery.theme, window, cx)
                .aria_label("Change description"),
        )
        .into_any_element()
}
