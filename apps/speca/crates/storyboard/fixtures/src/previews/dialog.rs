use super::Host;
use components::{Button, ButtonVariant, Dialog, DialogAction, Input, Label, UiText};
use gpui::{AnyElement, Context, Div, Role, Window, div, prelude::*};

pub(super) fn trigger<H: Host>(
    host: &H,
    cx: &Context<H>,
    label: &'static str,
    variant: ButtonVariant,
) -> Div {
    div().flex().flex_col().gap_2().meta_text().child(
        Button::new("open", label)
            .popup_trigger()
            .variant(variant)
            .expanded(host.enabled("Open"))
            .disabled(host.enabled("Disabled"))
            .on_click(cx.listener(move |host, _, _, cx| {
                host.set("Open", 1);
                host.log(label);
                cx.notify();
            }))
            .render(host.theme())
            .debug_selector(|| "dialog-trigger".into()),
    )
}

#[derive(Default)]
struct Draft {
    name: String,
    created: String,
}

fn finish<H: Host>(host: &mut H, action: DialogAction, cx: &mut Context<H>) {
    if action == DialogAction::Confirm {
        let draft = host.state::<Draft>(cx);
        let name = draft.read(cx).name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        host.log(format!("Created “{name}”"));
        draft.update(cx, |draft, _| {
            draft.name.clear();
            draft.created = name;
        });
    } else {
        host.log("Cancelled");
    }
    host.set("Open", 0);
    cx.notify();
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let theme = host.theme();
    let draft = host.state::<Draft>(cx);
    let status = draft.read(cx).created.clone();
    trigger(host, cx, "Create change", ButtonVariant::Default)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .text_color(theme.muted_foreground)
                .when(!status.is_empty(), |s| {
                    s.child(format!("Created “{status}”."))
                }),
        )
        .when(host.enabled("Open"), |s| {
            let name = draft.read(cx).name.clone();
            let focus = window
                .use_state(cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
                .read(cx)
                .clone();
            let field = Input::new("dialog-name", name.clone())
                .placeholder("Update navigation")
                .focus_handle(&focus)
                .on_change(cx.listener(move |_, value: &String, _, cx| {
                    draft.update(cx, |draft, _| draft.name.clone_from(value));
                    cx.notify();
                }))
                .render(theme, window, cx)
                .aria_label("Name");
            s.child(
                Dialog::new("create-change", "Create change")
                    .description("Give the change a name. This example keeps it in memory.")
                    .body(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(Label::new("Name").for_control(&focus).render(theme))
                            .child(field),
                    )
                    .show_close(host.enabled("Close button"))
                    .cancel("Cancel")
                    .confirm("Create change")
                    .confirm_on_enter(&focus)
                    .confirm_disabled(name.trim().is_empty())
                    .on_action(cx.listener(|host, action, _, cx| finish(host, *action, cx)))
                    .render(theme, window, cx),
            )
        })
        .into_any_element()
}
