use super::Host;
use components::{AlertDialog, ButtonVariant, Dialog, DialogAction, Icon};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

use super::dialog::trigger;

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    trigger(host, cx, "Discard draft", ButtonVariant::Outline)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .text_color(t.muted_foreground)
                .child(if host.enabled("Discarded") {
                    "Draft discarded."
                } else {
                    "Draft retained."
                }),
        )
        .when(host.enabled("Open"), |s| {
            let dialog = Dialog::new("discard", "Discard this draft?")
                .description("This example only updates the status below.")
                .cancel("Keep draft")
                .confirm("Discard")
                .on_action(cx.listener(|host, action, _, cx| {
                    host.set("Open", 0);
                    if *action == DialogAction::Confirm {
                        host.set("Discarded", 1);
                        host.log("Discarded");
                    } else {
                        host.log("Cancelled");
                    }
                    cx.notify();
                }));
            let mut alert = AlertDialog::new(dialog).small(host.enabled("Size"));
            if host.enabled("Icon") {
                alert = alert.media(Icon::Warning);
            }
            s.child(alert.render(t, window, cx))
        })
        .into_any_element()
}
