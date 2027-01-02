use crate::{Story, previews::Host};
use components::{Attachment, AttachmentSize, AttachmentState, Icon, Spinner};
use gpui::prelude::*;
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Attachment",
    Icon::Paperclip,
    "A file card with an upload status and removal action.",
    {
        state: AttachmentState::Done,
        size: AttachmentSize::Default,
        vertical: false,
        open_on_click: false,
    },
    |host, _, cx| {
        let t = host.theme();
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
        if open_on_click {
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
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
