use super::Host;
use components::{Button, ButtonVariant, Input, Label, OverlayAlign, Placement, Popover};
use gpui::{AnyElement, Context, Window, div, prelude::*};

use super::sheet::side;

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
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
    let align = [OverlayAlign::Start, OverlayAlign::Center, OverlayAlign::End][host.value("Align")];
    Popover::new("edit-name", trigger, content)
        .header("Change name", "Choose a descriptive name for this draft.")
        .pinned(host.enabled("Pin open"))
        .placement(Placement {
            align,
            ..Placement::new(side(host))
        })
        .render(t, window, cx)
        .into_any_element()
}
