use crate::{Story, previews::Host};
use components::{Icon, MenuItem, Menubar};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Menubar",
    Icon::More,
    "A horizontal menu bar and its action list.",
    { pin_open: true },
    |host, window, cx| {
        Menubar::new(
            "editing",
            [
                MenuItem::submenu(
                    "File",
                    [
                        MenuItem::new(1, "New draft"),
                        MenuItem::new(2, "Open draft"),
                        MenuItem::separator(),
                        MenuItem::new(0, "Export").disabled(true),
                    ],
                ),
                MenuItem::submenu("Edit", [MenuItem::new(3, "Undo"), MenuItem::new(4, "Redo")]),
            ],
        )
        .pinned(pin_open)
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
            host.set("Action", *index);
            host.log(format!("Selected item {index}"));
            cx.notify();
        }))
        .render(host.theme(), window, cx)
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
