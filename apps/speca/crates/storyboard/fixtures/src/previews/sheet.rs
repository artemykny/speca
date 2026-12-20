use super::Host;
use components::{ButtonVariant, Dialog, OverlaySide, Sheet};
use gpui::{AnyElement, Context, Window, div, prelude::*};

use super::dialog::trigger;

pub const SIDES: &[&str] = &["Top", "Right", "Bottom", "Left"];

pub(super) fn side<H: Host>(host: &H) -> OverlaySide {
    [
        OverlaySide::Top,
        OverlaySide::Right,
        OverlaySide::Bottom,
        OverlaySide::Left,
    ][host.value("Side")]
}

pub(super) fn details<H: Host>(cx: &Context<H>) -> Dialog {
    Dialog::new("details", "Change details")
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
        .on_action(cx.listener(|host, _, _, cx| {
            host.set("Open", 0);
            host.log("Closed details");
            cx.notify();
        }))
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    trigger(host, cx, "Open sheet", ButtonVariant::Outline)
        .when(host.enabled("Open"), |s| {
            let dialog = details(cx).show_close(host.enabled("Close button"));
            s.child(
                Sheet::new(dialog)
                    .side(side(host))
                    .render(host.theme(), window, cx),
            )
        })
        .into_any_element()
}
