use super::Host;
use components::{MenuItem, NavigationMenu};
use gpui::{AnyElement, Context, Window, prelude::*};

use super::dropdown_menu::with_status;

pub const PAGES: &[&str] = &["Changes", "Files", "Reviews", "Settings"];

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let page = host.value("Page");
    let menu = NavigationMenu::new(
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
    .on_select(cx.listener(|host, index: &usize, _, cx| {
        host.set("Page", *index);
        host.log(format!("Selected {}", PAGES[*index]));
        cx.notify();
    }))
    .render(host.theme(), window, cx)
    .aria_label("Workspace");
    with_status(menu, format!("Selected: {}", PAGES[page]), host.theme())
}
