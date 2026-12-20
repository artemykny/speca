use super::Host;
use components::{Button, Toast, ToastKind, Toaster};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let key = host.state::<()>(cx).entity_id();
    let toaster = Toaster::new(("notifications", key), window, cx);
    let sender = toaster.clone();
    let examples = [
        (
            ToastKind::Success,
            "Changes saved",
            "Your draft is ready for review.",
        ),
        (ToastKind::Info, "New comment", "A reviewer left a comment."),
        (
            ToastKind::Warning,
            "Unsaved edits",
            "Save the draft before leaving.",
        ),
        (
            ToastKind::Error,
            "Save failed",
            "Check your connection and try again.",
        ),
        (ToastKind::Loading, "Saving changes", "Uploading the draft."),
        (
            ToastKind::Neutral,
            "Draft updated",
            "The latest edits are available.",
        ),
    ];
    let button = Button::new("show", "Show notification")
        .on_click(cx.listener(move |host, _, _, cx| {
            let (kind, title, description) = examples[host.value("Type")];
            let mut toast = Toast::new(title).description(description).kind(kind);
            if host.enabled("Action") {
                toast = toast.action(
                    "View",
                    cx.listener(|host, _, _, cx| {
                        host.log("Viewed draft");
                        cx.notify();
                    }),
                );
            }
            sender.add(toast, cx);
            host.log(title);
            cx.notify();
        }))
        .render(host.theme())
        .debug_selector(|| "show-toast".into());
    div()
        .child(button)
        .child(toaster.render(host.theme(), window, cx))
        .into_any_element()
}
