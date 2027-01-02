use super::Host;
use components::{Orientation, Separator, Theme, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let vertical = host.enabled("Vertical");
    div()
        .flex()
        .ui_text()
        .gap_3()
        .when_else(
            vertical,
            |s| s.h(px(Theme::CONTROL_HEIGHT)).items_center(),
            |s| s.flex_col().w(px(288.)),
        )
        .child("Change details")
        .child(
            Separator::new()
                .orientation(if vertical {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                })
                .render(t),
        )
        .child(
            div()
                .text_color(t.muted_foreground)
                .child("Files and history"),
        )
        .into_any_element()
}
