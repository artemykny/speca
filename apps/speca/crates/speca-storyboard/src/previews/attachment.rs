use super::Host;
use components::{Attachment, AttachmentSize, AttachmentState, Icon, Spinner};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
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
        .on_remove(cx.listener(|host, _, _, cx| {
            host.log("Clicked Remove");
            cx.notify();
        }));
    if host.enabled("Open on click") {
        file = file.on_open(cx.listener(|host, _, _, cx| {
            host.log("Clicked Open");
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
    .into_any_element()
}
