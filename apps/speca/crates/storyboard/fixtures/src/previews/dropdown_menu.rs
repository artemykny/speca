use super::Host;
use components::{Button, ButtonVariant, DropdownMenu, DropdownMenuSize, MenuItem};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let watching = host.enabled("Watching");
    let filter = host.value("Filter");
    let menus = host.case() == 1;
    let trigger = Button::new("change-actions", "Change actions")
        .popup_trigger()
        .variant(ButtonVariant::Outline)
        .render(t)
        .debug_selector(|| "dropdown-trigger".into());
    let mut items = vec![
        MenuItem::new(1, "Open draft"),
        MenuItem::new(2, "Duplicate"),
        MenuItem::separator(),
    ];
    if menus {
        items.push(MenuItem::submenu(
            "Show",
            [
                MenuItem::new(3, "All changes").radio(filter == 0),
                MenuItem::new(4, "My changes").radio(filter == 1),
            ],
        ));
        items.push(MenuItem::new(5, "Remove draft").destructive(true));
    } else {
        items.push(MenuItem::new(0, "Watch draft").checked(watching));
    }
    DropdownMenu::new("actions", trigger, items)
        .size([DropdownMenuSize::Default, DropdownMenuSize::Small][host.value("Size")])
        .pinned(host.enabled("Pin open"))
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
            match *index {
                0 => host.set("Watching", usize::from(!watching)),
                3 | 4 => host.set("Filter", *index - 3),
                _ => host.set("Action", *index),
            }
            host.log(format!("Selected item {index}"));
            cx.notify();
        }))
        .render(t, window, cx)
        .into_any_element()
}
