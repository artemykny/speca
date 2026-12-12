use components::{AlertDialog, ButtonVariant, Dialog, DialogAction, Icon};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

use super::dialog::trigger;
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Alert dialog",
    Icon::Warning,
    "Ask for confirmation before discarding a draft.",
    render,
)
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Icon", false),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    trigger(gallery, cx, "Discard draft", ButtonVariant::Outline)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .text_color(t.muted_foreground)
                .child(if gallery.story.enabled("Discarded") {
                    "Draft discarded."
                } else {
                    "Draft retained."
                }),
        )
        .when(gallery.story.enabled("Open"), |s| {
            let dialog = Dialog::new("discard", "Discard this draft?")
                .description("This example only updates the status below.")
                .cancel("Keep draft")
                .confirm("Discard")
                .on_action(cx.listener(|gallery, action, _, cx| {
                    gallery.story.set("Open", 0);
                    if *action == DialogAction::Confirm {
                        gallery.story.set("Discarded", 1);
                        gallery.story.log("Discarded");
                    } else {
                        gallery.story.log("Cancelled");
                    }
                    cx.notify();
                }));
            let mut alert = AlertDialog::new(dialog).small(gallery.story.enabled("Size"));
            if gallery.story.enabled("Icon") {
                alert = alert.media(Icon::Warning);
            }
            s.child(alert.render(t, window, cx))
        })
        .into_any_element()
}
