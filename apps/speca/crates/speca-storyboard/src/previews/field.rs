use super::{Host, input};
use components::{Field, Input, Label};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let theme = host.theme();
    let invalid = host.case() == 1;
    let control = Input::new("name", input::value(host, cx))
        .invalid(invalid)
        .focus_handle(&focus)
        .on_change(input::change(cx))
        .render(theme, window, cx)
        .aria_label("Change name");
    let mut field = Field::new(
        "field",
        Label::new("Change name").for_control(&focus),
        control,
    )
    .description("Choose a name that describes the edit.");
    if invalid {
        field = field.error("Enter a change name.");
    }
    field
        .render(theme)
        .w(px(384.))
        .max_w_full()
        .into_any_element()
}
