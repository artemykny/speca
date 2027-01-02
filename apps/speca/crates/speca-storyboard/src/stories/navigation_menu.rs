use crate::{Story, previews::Host};
use components::{Icon, MenuItem, NavigationMenu};
use gpui::prelude::*;
use storyboard::{Host as _, component};

const PAGES: &[&str] = &["Changes", "Files", "Reviews", "Settings"];

pub(super) const STORY: Story = component!(
    "Navigation menu",
    Icon::Tabs,
    "Inline links and a menu of related destinations.",
    { pin_open: true },
    |host, window, cx| {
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
        .pinned(pin_open)
        .on_select(cx.listener(|host, index: &usize, _, cx| {
            host.set("Page", *index);
            host.log(format!("Selected {}", PAGES[*index]));
            cx.notify();
        }))
        .render(host.theme(), window, cx)
        .aria_label("Workspace")
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
