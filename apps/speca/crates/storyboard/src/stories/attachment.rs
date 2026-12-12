use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Attachment, AttachmentSize, AttachmentState, Button, ButtonVariant, Icon, Spinner,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Attachment",
    Icon::Paperclip,
    "Open or remove a file and inspect its upload state.",
    render,
)
.controls(&[
    Control::Choice(
        "State",
        &["Idle", "Uploading", "Processing", "Error", "Done"],
        4,
    ),
    Control::Choice("Size", &["Default", "Small", "Extra small"], 0),
    Control::Toggle("Vertical", false),
    Control::Toggle("Open on click", false),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let removed = gallery.story.enabled("Removed");
    let state = [
        AttachmentState::Idle,
        AttachmentState::Uploading,
        AttachmentState::Processing,
        AttachmentState::Error,
        AttachmentState::Done,
    ][gallery.story.value("State")];
    let size = [
        AttachmentSize::Default,
        AttachmentSize::Small,
        AttachmentSize::ExtraSmall,
    ][gallery.story.value("Size")];
    let toggle = cx.listener(move |gallery, _, _, cx| {
        gallery.story.set("Removed", usize::from(!removed));
        gallery.story.log(if removed {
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
        let vertical = gallery.story.enabled("Vertical");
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
        if gallery.story.enabled("Open on click") {
            file = file.on_open(cx.listener(|gallery, _, _, cx| {
                gallery.story.log("Opened navigation.md");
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
        .text_size(px(14.))
        .line_height(px(20.))
        .gap_4()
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn remove_does_not_open_the_attachment(cx: &mut gpui::TestAppContext) {
    use crate::catalog::StoryState;
    use gpui::Modifiers;
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = StoryState::new(&STORY, 0);
        gallery.story.set("Open on click", 1);
        gallery.expanded = true;
        gallery
    });
    let card = cx.debug_bounds("attachment-card").unwrap();
    cx.simulate_click(card.center(), Modifiers::none());
    let mut remove = card.center();
    remove.x = card.right() - px(21.);
    cx.simulate_click(remove, Modifiers::none());
    gallery.read_with(cx, |gallery, _| {
        assert!(gallery.story.enabled("Removed"));
        assert_eq!(gallery.story.actions.len(), 2);
        assert_eq!(gallery.story.actions[0], "Removed navigation.md");
        assert_eq!(gallery.story.actions[1], "Opened navigation.md");
    });
}
