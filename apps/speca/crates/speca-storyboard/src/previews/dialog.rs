use super::{Host, input};
use components::{Dialog, Input, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let focus = input::focus(window, cx);
    let field = Input::new("dialog-name", "Update navigation")
        .focus_handle(&focus)
        .render(t, window, cx)
        .aria_label("Name");
    Dialog::new("create-change", "Create change")
        .inline()
        .description("Give the change a name.")
        .body(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Label::new("Name").for_control(&focus).render(t))
                .child(field),
        )
        .show_close(host.enabled("Close button"))
        .cancel("Cancel")
        .confirm("Create change")
        .confirm_disabled(host.enabled("Disabled"))
        .render(t, window, cx)
}
