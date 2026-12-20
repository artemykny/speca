use super::Host;
use components::{ContextMenu, MenuItem};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

use super::dropdown_menu::with_status;

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let actions = ["No action selected.", "Opened", "Duplicated", "Deleted"];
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
    let menu = ContextMenu::new(
        "context",
        target,
        [
            MenuItem::new(1, "Open"),
            MenuItem::new(2, "Duplicate"),
            MenuItem::separator(),
            MenuItem::new(3, "Delete")
                .destructive(host.enabled("Allow delete"))
                .disabled(!host.enabled("Allow delete")),
        ],
    )
    .on_select(cx.listener(move |host, index: &usize, _, cx| {
        host.set("Action", *index);
        host.log(actions[*index]);
        cx.notify();
    }))
    .render(t, window, cx);
    with_status(menu, actions[host.value("Action")], t)
}
