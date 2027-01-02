use super::Host;
use super::input;
use components::{Input, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    div()
        .w(px(288.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Label::new("Change name")
                .for_control(&focus)
                .render(host.theme())
                .debug_selector(|| "name-label".into()),
        )
        .child(
            Input::new("name", input::value(host, cx))
                .placeholder("Update navigation")
                .focus_handle(&focus)
                .on_change(input::change(cx))
                .render(host.theme(), window, cx)
                .aria_label("Change name"),
        )
        .into_any_element()
}
