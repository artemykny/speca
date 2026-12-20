use super::Host;
use components::{Button, ButtonVariant, DropdownMenu, DropdownMenuSize, MenuItem, Theme, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub(super) fn with_status(
    menu: impl IntoElement,
    message: impl Into<gpui::SharedString>,
    theme: Theme,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .ui_text()
        .child(menu)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .meta_text()
                .text_color(theme.muted_foreground)
                .child(message.into()),
        )
        .into_any_element()
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let watching = host.enabled("Watching");
    let filter = host.value("Filter");
    let menus = host.case() == 1;
    let actions = [
        "Draft ready",
        "Opened draft",
        "Duplicated draft",
        "All changes",
        "My changes",
        "Draft removed",
    ];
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
        items.push(MenuItem::new(0, "Watch updates").checked(watching));
    }
    let menu = DropdownMenu::new("actions", trigger, items)
        .size([DropdownMenuSize::Default, DropdownMenuSize::Small][host.value("Size")])
        .on_select(cx.listener(move |host, index: &usize, _, cx| {
            if *index == 0 {
                host.set("Watching", usize::from(!watching));
                host.log(if watching {
                    "Muted updates"
                } else {
                    "Watching updates"
                });
            } else {
                if matches!(*index, 3 | 4) {
                    host.set("Filter", *index - 3);
                }
                host.set("Action", *index);
                host.log(actions[*index]);
            }
            cx.notify();
        }))
        .render(t, window, cx);
    let mut status = format!("{}.", actions[host.value("Action")]);
    if !menus {
        status.push_str(if watching {
            " Watching updates."
        } else {
            " Updates muted."
        });
    }
    with_status(menu, status, t)
}
