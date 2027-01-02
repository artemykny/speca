use super::Host;
use components::{MenuItem, NavigationMenu};
use gpui::{AnyElement, Context, Window, prelude::*};

pub const PAGES: &[&str] = &["Changes", "Files", "Reviews", "Settings"];

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    NavigationMenu::new(
        "workspace",
        [
            MenuItem::submenu(
                "Workspace",
                PAGES[..3]
                    .iter()
                    .enumerate()
                    .map(|(index, &name)| MenuItem::new(index, name)),
            ),
            MenuItem::new(3, PAGES[3]),
        ],
    )
    .pinned(host.enabled("Pin open"))
    .on_select(cx.listener(|host, index: &usize, _, cx| {
        host.set("Page", *index);
        host.log(format!("Selected {}", PAGES[*index]));
        cx.notify();
    }))
    .render(host.theme(), window, cx)
    .aria_label("Workspace")
    .into_any_element()
}
