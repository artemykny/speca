use crate::{Gallery, catalog::Story};
use components::{Alert, AlertVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Alert",
    Icon::Info,
    "Communicate a status or a problem that needs attention.",
    render,
)
.passive();

fn render(gallery: &Gallery, window: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    div()
        .flex()
        .flex_col()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .gap_4()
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
                .icon(Icon::Info)
                .render(t),
        )
        .into_any_element()
}
