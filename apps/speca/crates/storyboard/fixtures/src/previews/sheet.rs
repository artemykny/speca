use super::Host;
use components::{Dialog, OverlaySide, Sheet};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub const SIDES: &[&str] = &["Top", "Right", "Bottom", "Left"];

pub(super) fn side<H: Host>(host: &H) -> OverlaySide {
    [
        OverlaySide::Top,
        OverlaySide::Right,
        OverlaySide::Bottom,
        OverlaySide::Left,
    ][host.value("Side")]
}

pub(super) fn details() -> Dialog {
    Dialog::new("details", "Change details")
        .inline()
        .description("Review the files included in this draft.")
        .body(
            div()
                .flex()
                .flex_col()
                .px_4()
                .gap_1()
                .child("navigation.md")
                .child("search.md"),
        )
        .cancel("Close")
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let dialog = details().show_close(host.enabled("Close button"));
    Sheet::new(dialog)
        .side(side(host))
        .render(host.theme(), window, cx)
}
