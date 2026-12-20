use super::Host;
use components::{MenuItem, Menubar};
use gpui::{AnyElement, Context, Window};

use super::dropdown_menu::with_status;

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let actions = [
        "Choose an action.",
        "New draft created",
        "Draft opened",
        "Last edit undone",
        "Last edit restored",
    ];
    let menu = Menubar::new(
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
    .on_select(cx.listener(move |host, index: &usize, _, cx| {
        host.set("Action", *index);
        host.log(actions[*index]);
        cx.notify();
    }))
    .render(host.theme(), window, cx);
    with_status(menu, actions[host.value("Action")], host.theme())
}
