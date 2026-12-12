use crate::{Gallery, catalog::Story};
use components::{Icon, Marker, MarkerVariant};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Marker",
    Icon::CheckCircle,
    "Mark a milestone or separate groups of messages.",
    render,
)
.passive();

fn render(gallery: &Gallery, window: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    div()
        .flex()
        .flex_col()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .gap_6()
        .child(
            Marker::new("Review completed")
                .icon(Icon::CheckCircle)
                .render(t),
        )
        .child(
            Marker::new("New updates")
                .variant(MarkerVariant::Separator)
                .render(t),
        )
        .child(
            Marker::new("Today")
                .variant(MarkerVariant::Border)
                .render(t),
        )
        .into_any_element()
}
