use crate::{Story, previews::Host};
use components::{Button, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, MenuItem};
use gpui::prelude::*;
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Dropdown menu",
    Icon::ChevronDown,
    "Action rows with a checkbox or a nested radio group.",
    { pin_open: true, size: DropdownMenuSize::Default, watching: false, submenus: false },
    "Actions" => |host, window, cx| {
        let t = host.theme();
        let filter = host.value("Filter");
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
        if submenus {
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
            .size(size)
            .pinned(pin_open)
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
    },
    "Submenus" => props(submenus: true),
);

#[cfg(all(test, debug_assertions))]
mod tests;
