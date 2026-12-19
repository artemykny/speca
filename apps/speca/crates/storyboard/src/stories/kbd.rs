use crate::{Gallery, catalog::Story};
use components::{Icon, Kbd, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Kbd",
    Icon::Keyboard,
    "Show the keys for a shortcut.",
    render,
)
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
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
