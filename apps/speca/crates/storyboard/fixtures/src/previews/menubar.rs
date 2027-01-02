use super::Host;
use components::{MenuItem, Menubar};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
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
    .pinned(host.enabled("Pin open"))
    .on_select(cx.listener(move |host, index: &usize, _, cx| {
        host.set("Action", *index);
        host.log(format!("Selected item {index}"));
        cx.notify();
    }))
    .render(host.theme(), window, cx)
    .into_any_element()
}
