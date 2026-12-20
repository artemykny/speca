use super::Host;
use components::{Icon, Marker, MarkerVariant};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();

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
