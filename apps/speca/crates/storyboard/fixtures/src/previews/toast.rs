use super::Host;
use components::{Toast, ToastKind};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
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
    let notification =
        |(kind, title, description)| Toast::new(title).description(description).kind(kind);
    let mut current = notification(examples[host.value("Type")]);
    if host.enabled("Action") {
        current = current.action("View", |_, _, _| {});
    }
    let toasts = if host.case() == 0 {
        vec![current]
    } else {
        vec![
            notification(examples[2]),
            notification(examples[1]),
            current,
        ]
    };
    Toast::render_stack(&toasts, host.case() == 2, host.theme()).into_any_element()
}
