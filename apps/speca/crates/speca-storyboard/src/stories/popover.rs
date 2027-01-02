use crate::{Story, previews::Host};
use components::{
    Button, ButtonVariant, Icon, Input, Label, OverlayAlign, OverlaySide, Placement, Popover,
};
use gpui::{div, prelude::*};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Popover",
    Icon::Pencil,
    "A form positioned relative to its trigger.",
    { pin_open: true, side: OverlaySide::Bottom, align: OverlayAlign::Center },
    |host, window, cx| {
        let t = host.theme();
        let value = host.state::<Option<String>>(cx);
        let name = value
            .read(cx)
            .clone()
            .unwrap_or_else(|| "Update navigation".to_owned());
        let focus = window
            .use_state(cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
            .read(cx)
            .clone();
        let trigger = Button::new("edit", "Edit change name")
            .popup_trigger()
            .variant(ButtonVariant::Outline)
            .render(t)
            .debug_selector(|| "popover-trigger".into());
        let content = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Label::new("Name").for_control(&focus).render(t))
            .child(
                Input::new("popover-name", name)
                    .focus_handle(&focus)
                    .on_change(cx.listener(move |host, text: &String, _, cx| {
                        value.update(cx, |value, _| *value = Some(text.clone()));
                        host.log(format!("Name changed to “{text}”"));
                        cx.notify();
                    }))
                    .render(t, window, cx)
                    .aria_label("Name"),
            );
        Popover::new("edit-name", trigger, content)
            .header("Change name", "Choose a descriptive name for this draft.")
            .pinned(pin_open)
            .placement(Placement {
                align,
                ..Placement::new(side)
            })
            .render(t, window, cx)
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
