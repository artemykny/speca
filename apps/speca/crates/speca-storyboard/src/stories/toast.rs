use crate::{Story, previews::Host};
use components::{Icon, Toast, ToastKind};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Toast",
    Icon::CheckCircle,
    "A notification with an optional action, alone or in a stack.",
    {
        r#type: choice(&["Success", "Info", "Warning", "Error", "Loading", "Neutral"], 0),
        action: false,
        layout: Layout::Single,
    },
    "Default" => |host, _, cx| {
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
        let mut current = notification(examples[r#type]);
        if action {
            current = current.action("View", mock!(cx, on_action));
        }
        let toasts = if matches!(layout, Layout::Single) {
            vec![current]
        } else {
            vec![
                notification(examples[2]),
                notification(examples[1]),
                current,
            ]
        };
        Toast::render_stack(&toasts, matches!(layout, Layout::Expanded), host.theme())
    },
    "Stacked" => props(layout: Layout::Stacked),
    "Expanded" => props(layout: Layout::Expanded),
);

#[derive(Clone, Copy, strum::VariantNames, strum::VariantArray)]
enum Layout {
    Single,
    Stacked,
    Expanded,
}

#[cfg(all(test, debug_assertions))]
mod tests;
