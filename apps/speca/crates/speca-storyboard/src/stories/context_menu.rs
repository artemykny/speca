use crate::{Story, previews::Host};
use components::{ContextMenu, Icon, MenuItem};
use gpui::{Role, div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Context menu",
    Icon::Button,
    "A contextual action list with disabled or destructive items.",
    { pin_open: true, allow_delete: false },
    |host, window, cx| {
        let t = host.theme();
        let target = div()
            .id("target")
            .debug_selector(|| "context-target".into())
            .role(Role::Button)
            .tab_index(0)
            .aria_label("Open context menu")
            .w(px(384.).min(window.viewport_size().width * 0.85))
            .h(px(160.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(components::Theme::RADIUS_LG))
            .border_1()
            .border_dashed()
            .border_color(t.border)
            .focus_visible(|mut s| {
                s.border_style = Some(gpui::BorderStyle::Solid);
                s.border_2().border_color(t.ring.opacity(0.5))
            })
            .child("Right-click or press Shift+F10");
        ContextMenu::new(
            "context",
            target,
            [
                MenuItem::new(1, "Open"),
                MenuItem::new(2, "Duplicate"),
                MenuItem::separator(),
                MenuItem::new(3, "Delete")
                    .destructive(allow_delete)
                    .disabled(!allow_delete),
            ],
        )
        .pinned(pin_open)
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
            host.set("Action", *index);
            host.log(format!("Selected item {index}"));
            cx.notify();
        }))
        .render(t, window, cx)
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
