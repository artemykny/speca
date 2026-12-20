use super::Host;
use components::{
    Attachment, AttachmentSize, AttachmentState, Button, ButtonVariant, Icon, Spinner, UiText,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let removed = host.enabled("Removed");
    let state = [
        AttachmentState::Idle,
        AttachmentState::Uploading,
        AttachmentState::Processing,
        AttachmentState::Error,
        AttachmentState::Done,
    ][host.value("State")];
    let size = [
        AttachmentSize::Default,
        AttachmentSize::Small,
        AttachmentSize::ExtraSmall,
    ][host.value("Size")];
    let toggle = cx.listener(move |host, _, _, cx| {
        host.set("Removed", usize::from(!removed));
        host.log(if removed {
            "Restored navigation.md"
        } else {
            "Removed navigation.md"
        });
        cx.notify();
    });
    let content = if removed {
        Button::new("restore", "Restore attachment")
            .variant(ButtonVariant::Outline)
            .on_click(toggle)
            .render(t)
    } else {
        let vertical = host.enabled("Vertical");
        let mut file = Attachment::new("file", "navigation.md")
            .description(match state {
                AttachmentState::Idle => "Ready to upload",
                AttachmentState::Uploading => "Uploading…",
                AttachmentState::Processing => "Processing…",
                AttachmentState::Error => "Upload failed",
                AttachmentState::Done => "Markdown · 4 KB",
            })
            .size(size)
            .state(state)
            .vertical(vertical)
            .on_remove(toggle);
        if host.enabled("Open on click") {
            file = file.on_open(cx.listener(|host, _, _, cx| {
                host.log("Opened navigation.md");
                cx.notify();
            }));
        }
        match state {
            AttachmentState::Uploading | AttachmentState::Processing => file.media(
                Spinner::new()
                    .size(if vertical { 24. } else { 16. })
                    .render(t),
            ),
            AttachmentState::Error => file.icon(Icon::Warning),
            _ => file.icon(Icon::FileText),
        }
        .render(t)
        .debug_selector(|| "attachment-card".into())
    };
    let status = if removed {
        "Attachment removed."
    } else {
        "One file attached."
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .meta_text()
        .gap_2()
        .child(content)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(status)
                .text_color(t.muted_foreground)
                .child(status),
        )
        .into_any_element()
}
