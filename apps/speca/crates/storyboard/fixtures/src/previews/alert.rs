use super::Host;
use components::{Alert, AlertVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    div()
        .flex()
        .flex_col()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .gap_2()
        .child(
            Alert::new("ready", "Ready for review")
                .description("Your draft contains three updated files.")
                .icon(Icon::Info)
                .render(t),
        )
        .child(
            Alert::new("error", "Could not save")
                .variant(AlertVariant::Destructive)
                .description("Check your connection and try again.")
                .icon(Icon::Warning)
                .render(t),
        )
        .into_any_element()
}
