use crate::{Story, previews::Host};
use components::{Icon, Kbd, UiText};
use gpui::{div, prelude::*};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Kbd",
    Icon::Keyboard,
    "Show the keys for a shortcut.",
    { label: text("Open search"), key: text("K") },
    |host, _, _| {
        let modifier = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl"
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .ui_text()
            .child(label)
            .child(Kbd::group([modifier, &key], host.theme()))
    },
)
.passive();
