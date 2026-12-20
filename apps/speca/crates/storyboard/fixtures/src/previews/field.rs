use super::Host;
use super::input;
use components::{Button, Field, Input, Label, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

fn submit<H: Host>(host: &mut H, name: &str, cx: &mut Context<H>) {
    host.set("Submitted", 1);
    host.log(if name.trim().is_empty() {
        "Missing change name"
    } else {
        "Saved change name"
    });
    cx.notify();
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let theme = host.theme();
    let name = input::value(host, cx);
    let submitted = host.enabled("Submitted");
    let invalid = submitted && name.trim().is_empty();
    let control = Input::new("name", name.clone())
        .invalid(invalid)
        .focus_handle(&focus)
        .on_change(input::change(cx))
        .on_submit(cx.listener(|host, name: &String, _, cx| submit(host, name, cx)))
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
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_3()
        .child(field.render(theme))
        .child(
            div()
                .flex()
                .gap_2()
                .items_center()
                .justify_end()
                .when(submitted && !invalid, |s| {
                    s.child(
                        div()
                            .meta_text()
                            .min_w_0()
                            .flex_1()
                            .text_color(theme.muted_foreground)
                            .child(format!("Saved “{}”.", name.trim())),
                    )
                })
                .child(
                    Button::new("save", "Save name")
                        .on_click(cx.listener(|host, _, _, cx| {
                            let name = input::value(host, cx);
                            submit(host, &name, cx)
                        }))
                        .render(theme),
                ),
        )
        .into_any_element()
}
