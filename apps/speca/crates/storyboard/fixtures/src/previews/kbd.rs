use super::Host;
use components::{Kbd, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    div()
        .flex()
        .items_center()
        .gap_2()
        .ui_text()
        .child("Open search")
        .child(Kbd::group(
            [
                if cfg!(target_os = "macos") {
                    "⌘"
                } else {
                    "Ctrl"
                },
                "K",
            ],
            t,
        ))
        .into_any_element()
}
